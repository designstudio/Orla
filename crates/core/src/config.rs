//! Settings. One TOML file; anything missing or wrong falls back to its default.
use crate::color::Color;
use crate::feeds::Town;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

macro_rules! choice {
    ($(#[$m:meta])* $n:ident { $($v:ident),+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $n { #[default] $($v),+ }
        impl $n { pub const ALL: &'static [$n] = &[$($n::$v),+]; }
    };
}

choice!(Edge { Bottom, Top });
choice!(
    /// Which open apps the bar of a screen shows, when there is one on every screen. `MainAndOwn`: all of them on the
    /// main one, elsewhere those with a window there. `Own`: on each those with a window there; pins stay on the main one.
    AppsOn { Everywhere, MainAndOwn, Own }
);
choice!(
    /// When the bar leaves by itself.
    Hide { Never, Covered, Always }
);
choice!(
    /// Which news of the agents in T3 Code the pill tells: none, only when one cannot go on alone, or also when one is done.
    Agents { Off, Needed, All }
);
choice!(
    /// What the disk island tells: the space that is left, or how busy the drive is.
    DiskShows { Free, Activity }
);
choice!(Glass { Live, Wallpaper, Solid });
choice!(Theme { Dark, Light, Auto });
choice!(MotionStyle { Springy, Calm });
choice!(MotionSpeed { Normal, Relaxed, Snappy });
choice!(Clock { Auto, H24, H12 });
choice!(Units { Celsius, Fahrenheit });
choice!(Size { Normal, Small, Large, Larger });
choice!(Engine { Google, DuckDuckGo, Bing, Brave });

impl Size {
    pub fn factor(self) -> f32 {
        match self {
            Size::Small => 0.88,
            Size::Normal => 1.0,
            Size::Large => 1.14,
            Size::Larger => 1.3,
        }
    }
}

impl Engine {
    pub fn url(self, q: &str) -> String {
        let base = match self {
            Engine::Google => "https://www.google.com/search?q=",
            Engine::DuckDuckGo => "https://duckduckgo.com/?q=",
            Engine::Bing => "https://www.bing.com/search?q=",
            Engine::Brave => "https://search.brave.com/search?q=",
        };
        format!("{base}{}", crate::search::encode(q))
    }
    pub fn name(self) -> &'static str {
        match self {
            Engine::Google => "Google",
            Engine::DuckDuckGo => "DuckDuckGo",
            Engine::Bing => "Bing",
            Engine::Brave => "Brave",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Island {
    Status,
    Pill,
    Apps,
    Memory,
    Cpu,
    Disk,
    Network,
    Github,
    ScreenTime,
    Wallpaper,
    Tray,
    ShowDesktop,
}

impl Island {
    pub const ALL: &'static [Island] = &[
        Island::Status,
        Island::Pill,
        Island::Apps,
        Island::Memory,
        Island::Cpu,
        Island::Disk,
        Island::Network,
        Island::Github,
        Island::ScreenTime,
        Island::Wallpaper,
        Island::Tray,
        Island::ShowDesktop,
    ];
    /// The pill and the apps are the bar itself; the rest can be switched off.
    pub fn fixed(self) -> bool {
        matches!(self, Island::Pill | Island::Apps | Island::Status)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub islands: Islands,
    pub general: General,
    pub look: Look,
    pub bar: Bar,
    pub home: Home,
    pub weather: WeatherCfg,
    pub search: SearchCfg,
    pub alerts: Alerts,
    pub games: Games,
    pub feeds: Feeds,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    /// `auto`, or the code of one of the languages in `i18n`.
    pub language: String,
    pub name: String,
    pub size: Size,
    pub replace_taskbar: bool,
    pub win_key: bool,
    pub alt_tab: bool,
    pub media_keys: bool,
    /// Win+V opens our list of copied things.
    pub clips_key: bool,
    /// Folders and Win+E open the file manager in here.
    #[serde(alias = "own_apps")]
    pub own_files: bool,
    /// Ctrl+Shift+Esc and Ctrl+Alt+Del open the task manager in here.
    pub smooth_snip: Option<bool>,
    pub own_tasks: bool,
    /// A right click on the desktop opens the menu in here, and Ctrl+V there copies with us.
    pub own_desktop: bool,
    /// Alt+Space opens the quick search.
    pub find_key: bool,
    pub settings_key: u8,
    pub clock: Clock,
    pub week_starts_monday: bool,
    /// New versions are fetched and put in place without a question.
    pub updates: bool,
    pub welcomed: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub theme: Theme,
    pub glass: Glass,
    /// 0.3 (clear) – 0.95 (nearly solid).
    pub tint: f32,
    /// `#rrggbb`; empty follows the wallpaper.
    pub accent: String,
    pub quick_style: u8,
    pub font: String,
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    pub genie: bool,
    pub marquee: bool,
    pub album_colour: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bar {
    pub edge: Edge,
    pub order: Vec<Island>,
    pub all_screens: bool,
    /// Only with a bar on every screen.
    pub apps_on: AppsOn,
    /// Open panels beside the bar without moving its islands.
    pub floating_panels: bool,
    pub hide: Hide,
    /// Only while the bar never hides.
    pub reserve_space: bool,
    pub work_area_gap: u8,
    pub edge_gap: u8,
    /// App icon size in device-independent pixels.
    pub icon_size: f32,
    pub magnify: bool,
    pub middle_click_closes: bool,
    pub labels: bool,
    pub disk: DiskShows,
    /// App ids. `None` until the first change: then the taskbar's own pins are used.
    pub pins: Option<Vec<String>>,
    pub hidden_apps: Vec<String>,
    pub icons: BTreeMap<String, String>,
    pub start_on_left: bool,
    pub start_folders: BTreeMap<String, String>,
    pub start_pins: Option<Vec<String>>,
    /// Persistent notification icon identities, in the order they were pinned.
    pub tray_pins: Vec<String>,
    pub all_tray_icons: bool,
}

impl Bar {
    pub fn toggle_tray_pin(&mut self, key: &str) {
        if self.tray_pins.iter().any(|k| k == key) {
            self.tray_pins.retain(|k| k != key);
        } else {
            self.tray_pins.push(key.to_owned());
            if !self.order.contains(&Island::Tray) {
                let at = self.order.iter().position(|i| *i == Island::Status).unwrap_or(0);
                self.order.insert(at, Island::Tray);
            }
        }
    }
}

impl Bar {
    pub const ICON_SIZE_MIN: f32 = 16.0;
    pub const ICON_SIZE_MAX: f32 = 32.0;
    pub const GAP_MAX: u8 = 32;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub media: bool,
    pub timer: bool,
    pub stash: bool,
    pub todo: bool,
    pub notifications: bool,
    pub calendar: bool,
    pub focus_minutes: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherCfg {
    pub town: Option<Town>,
    pub units: Units,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchCfg {
    pub engine: Engine,
    pub files: bool,
    pub recent: bool,
    /// Every app below the pins in Start; without it the search still finds them.
    pub all_apps: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub do_not_disturb: bool,
    pub in_pill: bool,
    pub codes: bool,
    pub seconds: u32,
    pub agents: Agents,
    /// Screenshots wait in the pill for a moment, to be dragged somewhere.
    pub shots: bool,
    pub muted: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Games {
    pub step_aside: bool,
    pub exes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Feeds {
    pub github: String,
    pub calendars: Vec<String>,
    pub clipboard: bool,
}


#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Control { Media, Tray, Network, Volume, Clock }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bell { #[default] Hidden, Pending, Always }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationStyle { Windows, Smooth, #[default] Island, Both }

impl NotificationStyle {
    pub fn floating(self) -> bool { matches!(self, Self::Smooth | Self::Both) }
    pub fn island(self) -> bool { matches!(self, Self::Island | Self::Both) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Anchor { Left, Center, Right }

/// Only presentation values belong here. Portable profiles never contain
/// notification preferences, locations, app identifiers or system settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Finish {
    pub gap: u8,
    pub radius: u8,
    pub status_radius: Option<u8>,
    pub blur: u8,
    pub shadows: bool,
    pub shadow_level: u8,
    pub shadow_rgb: u32,
    pub apps_rgb: Option<u32>,
    pub status_rgb: Option<u32>,
    pub opacity: Option<u8>,
    pub indicator: u8,
    pub badge_style: u8,
    pub badge_left: bool,
    pub scroll_rate: u8,
}

impl Default for Finish {
    fn default() -> Self {
        Self { gap: 20, radius: 26, status_radius: None, blur: 0, shadows: false,
            shadow_level: 45, shadow_rgb: 0, apps_rgb: None, status_rgb: None, opacity: None,
            indicator: 0, badge_style: 0, badge_left: false, scroll_rate: 32 }
    }
}

impl Finish {
    pub fn bounded(mut self) -> Self {
        self.gap = self.gap.min(36);
        self.radius = self.radius.min(26);
        self.status_radius = self.status_radius.map(|v| v.min(24));
        self.blur = self.blur.min(24);
        self.opacity = self.opacity.map(|v| v.clamp(30,95));
        self.shadow_level = self.shadow_level.min(100);
        self.indicator = self.indicator.min(3);
        self.badge_style = self.badge_style.min(2);
        self.scroll_rate = self.scroll_rate.clamp(16,64);
        self
    }
    pub fn corner(self, status: bool) -> f32 {
        if status { self.status_radius.unwrap_or(self.radius).min(24) as f32 } else { self.radius as f32 }
    }
    pub fn palette(self, mut p: crate::color::Palette, status: bool) -> crate::color::Palette {
        if let Some(opacity) = self.opacity {
            p.tint = crate::color::Palette::new(p.dark, p.accent, opacity as f32 / 100.0).tint;
        }
        if let Some(rgb) = if status { self.status_rgb } else { self.apps_rgb } {
            let tint = crate::color::rgb(rgb);
            let colour = |c: Color| c.mix(tint, if p.dark { 0.45 } else { 0.24 }).alpha(c.a);
            p.tint = (colour(p.tint.0), colour(p.tint.1));
            p.solid = colour(p.solid);
        }
        p
    }
    pub fn preset(index: usize) -> Self {
        match index {
            1 => Self { blur: 12, apps_rgb: Some(0x176b78), status_rgb: Some(0x176b78), opacity: Some(48),
                shadows: true, shadow_level: 32, shadow_rgb: 0x082734, ..Self::default() },
            2 => Self { radius: 12, status_radius: Some(12), blur: 6, opacity: Some(78), gap: 15,
                indicator: 2, badge_style: 1, shadows: true, ..Self::default() },
            3 => Self { radius: 20, blur: 18, apps_rgb: Some(0x6945aa), status_rgb: Some(0x305695),
                opacity: Some(65), shadows: true, shadow_level: 64, shadow_rgb: 0x311f58, ..Self::default() },
            _ => Self::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Islands {
    pub apps_anchor: Anchor,
    pub status_anchor: Anchor,
    /// Separate from the effective general flag, which old trial builds always saved as false.
    pub hide_windows: bool,
    pub enabled: bool,
    pub left: u16,
    pub right: u16,
    #[serde(flatten)]
    pub finish: Finish,
    pub finishes: BTreeMap<String, Finish>,
    pub anchors: BTreeMap<String, [Anchor; 2]>,
    /// Full order, including hidden entries. Only an explicit move changes it.
    pub controls: Vec<Control>,
    pub hidden_controls: Vec<Control>,
    pub auto_hide_media: bool,
    pub idle_weather: bool,
    pub sound_wave: bool,
    pub dynamic: bool,
    pub island_priority: u8,
    pub desktops: bool,
    pub preview_size: u8,
    pub preview_delay: u16,
    pub launcher: String,
    pub notification_style: NotificationStyle,
    pub hide_native_banners: bool,
    pub app_volume: bool,
    pub volume_step: u8,
    pub middle_mute: bool,
    pub ctrl_scroll: bool,
    pub ctrl_mute: bool,
    pub privacy: bool,
    pub microphone: bool,
    pub camera: bool,
    pub location: bool,
    pub battery: bool,
    pub battery_mono: bool,
    pub input_language: bool,
    pub bell: Bell,
    pub desktop_width: u8,
    pub switcher: bool,
    pub calendar: bool,
    pub monitors: BTreeMap<String, [u16; 2]>,
}

impl Default for Islands {
    fn default() -> Self {
        use Control::*;
        Self {
            apps_anchor: Anchor::Center, status_anchor: Anchor::Right, hide_windows: true,
            microphone: true, camera: true, location: false, battery: false, battery_mono: false,
            input_language: false, bell: Bell::Hidden, desktop_width: 0,
            dynamic: true, island_priority: 0, desktops: false, preview_size: 1, preview_delay: 450, launcher: String::new(), notification_style: NotificationStyle::Island, hide_native_banners: true, privacy: true, switcher: true, calendar: true,
            idle_weather: true, sound_wave: true,
            app_volume: true, volume_step: 10, middle_mute: false, ctrl_scroll: false, ctrl_mute: true,
            enabled: false, left: 12, right: 8, finish: Finish::default(), finishes: BTreeMap::new(), anchors: BTreeMap::new(),
            controls: vec![Media, Tray, Network, Volume, Clock], hidden_controls: vec![], auto_hide_media: false, monitors: Default::default(),
        }
    }
}

impl Islands {
    pub fn positions(&self, display: Option<&String>) -> [Anchor; 2] {
        display.and_then(|name| self.anchors.get(name)).copied().unwrap_or([self.apps_anchor, self.status_anchor])
    }
    pub fn finish_for(&self, display: Option<&String>) -> Finish {
        display.and_then(|name| self.finishes.get(name)).copied().unwrap_or(self.finish)
    }
    pub fn edit_finish(&mut self, display: Option<&String>) -> &mut Finish {
        display.and_then(|name| self.finishes.get_mut(name)).unwrap_or(&mut self.finish)
    }
    pub fn visible_controls(&self) -> impl Iterator<Item = Control> + '_ {
        self.controls.iter().copied().filter(|item| !self.hidden_controls.contains(item))
    }

    pub fn set_visible(&mut self, item: Control, visible: bool) {
        if visible {
            // Old builds removed hidden items, so fall back to their original slot.
            if !self.controls.contains(&item) {
                let defaults = Self::default().controls;
                let rank = |x: &Control| defaults.iter().position(|d| d == x);
                let at = self.controls.iter().position(|x| rank(x) > rank(&item)).unwrap_or(self.controls.len());
                self.controls.insert(at, item);
            }
            self.hidden_controls.retain(|x| *x != item);
        } else if self.visible_controls().count() > 1 && self.visible_controls().any(|x| x == item) {
            self.hidden_controls.push(item);
        }
    }

    pub fn swap_visible(&mut self, item: Control, other: Control) {
        let index = |key| self.controls.iter().position(|&x| x == key && !self.hidden_controls.contains(&x));
        if let (Some(a), Some(b)) = (index(item), index(other)) {
            self.controls.swap(a, b);
        }
    }
}

impl Config {
    /// Keep the optional WinRust tools linked, but leave their roles with Explorer.
    pub fn desktop_profile(&mut self, trial: bool) {
        let g = &mut self.general;
        g.welcomed = true;
        g.replace_taskbar = self.islands.hide_windows && !trial;
        g.own_files = false;
        g.own_tasks = false;
        g.own_desktop = false;
        g.win_key = false;
        g.alt_tab = self.islands.switcher && !trial;
        g.media_keys = false;
        g.find_key = false;
        g.clips_key = false;
        g.settings_key = 0;
        g.smooth_snip = Some(false);
        g.updates = false;
        self.bar.floating_panels = true;
        self.bar.order = vec![Island::Apps, Island::Status, Island::Pill];
        self.home.todo = false;
        self.home.calendar = false;
        self.home.timer = false;
        self.home.stash = false;
        self.feeds.clipboard = false;
        self.alerts.in_pill = self.home.notifications && self.islands.dynamic && self.islands.notification_style.island();
        self.alerts.codes = false;
        self.alerts.shots = false;
        self.islands.enabled = true;
        let mut seen = Vec::new();
        for &item in &self.islands.controls {
            if !seen.contains(&item) { seen.push(item); }
        }
        if seen.is_empty() { seen.push(Control::Clock); }
        self.islands.controls = seen;
        if self.islands.visible_controls().next().is_none() {
            self.islands.set_visible(self.islands.controls[0], true);
        }
    }

    pub fn desktop_defaults() -> Self {
        let mut c = Self::default();
        c.bar.icon_size = 24.0;
        c.bar.edge_gap = 3;
        c.bar.start_on_left = true;
        c.bar.magnify = false;
        c.look.tint = 0.43;
        c
    }
}

impl Default for General {
    fn default() -> Self {
        Self {
            language: crate::i18n::AUTO.into(),
            name: String::new(),
            size: Size::Normal,
            replace_taskbar: true,
            win_key: true,
            alt_tab: true,
            media_keys: true,
            clips_key: true,
            own_files: true,
            smooth_snip: None,
            own_tasks: true,
            own_desktop: true,
            find_key: true,
            settings_key: 0,
            clock: Clock::Auto,
            week_starts_monday: true,
            updates: true,
            welcomed: false,
        }
    }
}
impl Default for Look {
    fn default() -> Self {
        Self {
            theme: Theme::Auto,
            glass: Glass::Live,
            tint: 0.62,
            accent: String::new(),
            quick_style: 0,
            font: String::new(),
            style: MotionStyle::Springy,
            speed: MotionSpeed::Normal,
            genie: false,
            marquee: true,
            album_colour: true,
        }
    }
}
impl Default for Bar {
    fn default() -> Self {
        use Island::*;
        Self {
            edge: Edge::Bottom,
            order: vec![Disk, Memory, Cpu, Status, Pill, Apps],
            all_screens: true,
            apps_on: AppsOn::Everywhere,
            floating_panels: false,
            hide: Hide::Never,
            reserve_space: true,
            work_area_gap: 8,
            edge_gap: 8,
            icon_size: 26.0,
            magnify: true,
            middle_click_closes: false,
            labels: true,
            disk: DiskShows::Free,
            pins: None,
            hidden_apps: vec![],
            icons: BTreeMap::new(),
            start_on_left: false,
            start_folders: BTreeMap::new(),
            start_pins: None,
            tray_pins: vec![],
            all_tray_icons: false,
        }
    }
}
impl Default for Home {
    fn default() -> Self {
        Self { media: true, timer: true, stash: true, todo: true, notifications: true, calendar: true, focus_minutes: 25 }
    }
}
impl Default for WeatherCfg {
    fn default() -> Self {
        Self { town: None, units: Units::Celsius }
    }
}
impl Default for SearchCfg {
    fn default() -> Self {
        Self { engine: Engine::Google, files: true, recent: true, all_apps: true }
    }
}
impl Default for Alerts {
    fn default() -> Self {
        Self { do_not_disturb: false, in_pill: true, codes: true, seconds: 6, agents: Agents::Off, shots: true, muted: vec![] }
    }
}
impl Default for Games {
    fn default() -> Self {
        Self { step_aside: true, exes: vec![] }
    }
}
impl Default for Feeds {
    fn default() -> Self {
        Self { github: String::new(), calendars: vec![], clipboard: true }
    }
}

impl Config {
    /// One bad value must not throw away the whole file, so each section is read on its own.
    pub fn parse(text: &str) -> Config {
        let Ok(mut t) = text.parse::<toml::Table>() else { return Config::default() };
        // An island that is no more must not cost the order of the others.
        if let Some(order) = t.get_mut("bar").and_then(|b| b.get_mut("order")).and_then(|o| o.as_array_mut()) {
            order.retain(|i| i.as_str() != Some("ai"));
        }
        fn section<T: for<'a> Deserialize<'a> + Default + Serialize>(t: &toml::Table, k: &str) -> T {
            let Some(v) = t.get(k) else { return T::default() };
            if let Ok(x) = v.clone().try_into() {
                return x;
            }
            // Drop the keys that do not parse, keep the rest.
            let mut good = toml::Table::new();
            for (key, val) in v.as_table().into_iter().flatten() {
                let mut one = toml::Table::new();
                one.insert(key.clone(), val.clone());
                if toml::Value::Table(one).try_into::<T>().is_ok() {
                    good.insert(key.clone(), val.clone());
                }
            }
            toml::Value::Table(good).try_into().unwrap_or_default()
        }
        // Respect profiles that explicitly disabled animated notifications.
        if let Some(i) = t.get_mut("islands").and_then(|v| v.as_table_mut()) {
            if !i.contains_key("notification_style") && i.get("banners").and_then(|v| v.as_bool()) == Some(false) {
                i.insert("notification_style".into(), toml::Value::String("windows".into()));
            }
        }
        let mut c = Config {
            islands: section(&t, "islands"),
            general: section(&t, "general"),
            look: section(&t, "look"),
            bar: section(&t, "bar"),
            home: section(&t, "home"),
            weather: section(&t, "weather"),
            search: section(&t, "search"),
            alerts: section(&t, "alerts"),
            games: section(&t, "games"),
            feeds: section(&t, "feeds"),
        };
        let legacy = t.get("islands").is_none_or(|i| i.get("notification_style").is_none() && i.get("banners").is_none());
        if legacy && !c.alerts.in_pill {
            c.islands.notification_style = NotificationStyle::Windows;
        } else if !c.islands.dynamic && c.islands.notification_style == NotificationStyle::Island {
            c.islands.notification_style = NotificationStyle::Smooth;
        }
        c.repair();
        c
    }
    /// Does anything need the notifications of other programs? If not, nobody reads them.
    pub fn reads_notifications(&self) -> bool {
        self.home.notifications || self.alerts.in_pill || self.alerts.codes
    }
    pub fn repair(&mut self) {
        self.islands.finish = self.islands.finish.bounded();
        for f in self.islands.finishes.values_mut() { *f = f.bounded(); }
        // A language this version does not have, from a newer one or a typo, follows the system.
        if crate::i18n::find(&self.general.language).is_none() {
            self.general.language = crate::i18n::AUTO.into();
        }
        let mut seen = std::collections::HashSet::new();
        self.bar.order.retain(|i| seen.insert(*i));
        for (must, at) in [(Island::Pill, self.bar.order.len() / 2), (Island::Status, 0), (Island::Apps, usize::MAX)] {
            if !self.bar.order.contains(&must) {
                self.bar.order.insert(at.min(self.bar.order.len()), must);
            }
        }
        self.look.tint = if self.look.tint.is_finite() { self.look.tint.clamp(0.3, 0.95) } else { 0.62 };
        self.bar.work_area_gap = self.bar.work_area_gap.min(Bar::GAP_MAX);
        self.bar.edge_gap = self.bar.edge_gap.min(Bar::GAP_MAX);
        self.bar.icon_size = if self.bar.icon_size.is_finite() { self.bar.icon_size.clamp(Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX).round() } else { 26.0 };
        if !matches!(self.look.accent.as_str(), "" | "windows" | "mono") && Color::parse(&self.look.accent).is_none() {
            self.look.accent.clear();
        }
        self.alerts.seconds = self.alerts.seconds.clamp(2, 60);
        self.home.focus_minutes = self.home.focus_minutes.clamp(1, 240);
    }
    pub fn load(path: &Path) -> Config {
        let Some(t) = crate::store::read(path) else { return Config::default() };
        if t.parse::<toml::Table>().is_err() {
            // A slip made by hand would otherwise be lost for good with the next change.
            let _ = std::fs::copy(path, path.with_extension("broken.toml"));
        }
        Config::parse(&t)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        crate::store::write_atomic(path, text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn middle_click_keeps_the_old_default_and_remembers_the_choice() {
        let mut c = Config::parse("[bar]\nmagnify = false");
        assert!(!c.bar.middle_click_closes);
        c.bar.middle_click_closes = true;
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert!(saved.bar.middle_click_closes);
        assert!(!saved.bar.magnify);
    }

    #[test]
    fn preview_and_old_profiles_do_not_override_the_new_default() {
        let mut cfg = Config::parse("[general]\nreplace_taskbar = false\n[islands]\nleft = 23");
        cfg.desktop_profile(false);
        assert!(cfg.general.replace_taskbar);
        assert_eq!((cfg.islands.apps_anchor, cfg.islands.status_anchor), (Anchor::Center, Anchor::Right));
        cfg.desktop_profile(true);
        assert!(!cfg.general.replace_taskbar && cfg.islands.hide_windows);
        cfg.islands.hide_windows = false;
        cfg.islands.apps_anchor = Anchor::Right;
        let mut saved = Config::parse(&toml::to_string_pretty(&cfg).unwrap());
        saved.desktop_profile(false);
        assert!(!saved.general.replace_taskbar);
        assert_eq!((saved.islands.apps_anchor, saved.islands.left), (Anchor::Right, 23));
    }

    #[test]
    fn island_options_migrate_and_respect_trial_and_notification_preferences() {
        let mut cfg = Config::parse("[general]\nalt_tab = false\n[alerts]\nin_pill = false");
        cfg.desktop_profile(true);
        assert!(!cfg.general.alt_tab && cfg.islands.switcher);
        cfg.desktop_profile(false);
        assert!(cfg.general.alt_tab && !cfg.alerts.in_pill && cfg.islands.calendar && cfg.islands.privacy);
        cfg.home.notifications = false;
        cfg.islands.switcher = false;
        cfg.islands.calendar = false;
        let mut saved = Config::parse(&toml::to_string_pretty(&cfg).unwrap());
        saved.desktop_profile(false);
        assert!(!saved.reads_notifications() && !saved.general.alt_tab && !saved.islands.calendar);
    }

    #[test]
    fn system_icons_keep_legacy_preferences_and_round_trip() {
        let mut cfg = Config::parse("[islands]\nprivacy = false\nhidden_controls = ['volume']");
        cfg.desktop_profile(false);
        assert!(!cfg.islands.privacy && !cfg.islands.battery && cfg.islands.bell == Bell::Hidden);
        assert!(!cfg.islands.visible_controls().any(|c| c == Control::Volume));
        cfg.islands.bell = Bell::Pending;
        cfg.islands.desktop_width = 16;
        cfg.islands.microphone = false;
        cfg.islands.location = true;
        cfg.islands.input_language = true;
        let mut saved = Config::parse(&toml::to_string_pretty(&cfg).unwrap());
        saved.desktop_profile(false);
        assert_eq!(saved.islands, cfg.islands);
    }

    #[test]
    fn legacy_glass_and_monitor_finishes_round_trip() {
        let mut cfg = Config::parse("[islands]\nblur = 8\nradius = 13\nshadows = true\ngap = 17");
        let f = cfg.islands.finish;
        assert_eq!((f.radius, f.blur, f.shadows, f.gap), (13,8,true,17));
        assert_eq!(f.corner(true), 13.0);
        let display = "screen.2".to_owned();
        cfg.islands.finishes.insert(display.clone(), Finish::preset(3));
        cfg.islands.edit_finish(Some(&display)).status_radius = Some(9);
        let saved = Config::parse(&toml::to_string_pretty(&cfg).unwrap());
        assert_eq!(saved.islands.finish_for(None), f);
        assert_eq!(saved.islands.finish_for(Some(&display)).corner(true), 9.0);
        assert_eq!(saved.islands.finish_for(Some(&display)).corner(false), 20.0);
        assert_eq!(saved.islands.finishes, cfg.islands.finishes);
        let invalid = Finish { radius: 255, blur: 100, opacity: Some(0), scroll_rate: 0, ..f }.bounded();
        assert_eq!((invalid.radius,invalid.blur,invalid.opacity,invalid.scroll_rate),(26,24,Some(30),16));
    }

    #[test]
    fn notification_modes_round_trip_and_preserve_opt_out() {
        use NotificationStyle::*;
        assert_eq!(Config::parse("[islands]\nbanners = false").islands.notification_style, Windows);
        let mut c = Config::desktop_defaults();
        assert_eq!(c.islands.notification_style, Island);
        assert_eq!(Config::parse("[islands]\nbanners = true").islands.notification_style, Island);
        for (style, card, pill) in [(Smooth,true,false),(Windows,false,false),(Island,false,true),(Both,true,true)] {
            c.islands.notification_style = style;
            let mut saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
            saved.desktop_profile(false);
            assert_eq!((saved.islands.notification_style.floating(),saved.alerts.in_pill), (card,pill));
            assert!(saved.reads_notifications());
        }
    }

    #[test]
    fn controls_keep_custom_slots_across_hiding_and_restart() {
        use Control::*;
        let mut cfg = Config::desktop_defaults();
        cfg.islands.auto_hide_media = true;
        cfg.islands.swap_visible(Media, Network);
        cfg.islands.set_visible(Media, false);
        cfg.islands.set_visible(Tray, false);
        let mut saved = Config::parse(&toml::to_string_pretty(&cfg).unwrap());
        saved.desktop_profile(false);
        let bar = &mut saved.islands;
        assert!(bar.auto_hide_media);
        assert_eq!(bar.visible_controls().collect::<Vec<_>>(), [Network, Volume, Clock]);
        bar.swap_visible(Network, Volume);
        bar.set_visible(Tray, true);
        bar.set_visible(Media, true);
        assert_eq!(bar.visible_controls().collect::<Vec<_>>(), [Volume, Tray, Media, Network, Clock]);
    }

    #[test]
    fn legacy_hidden_player_returns_to_the_left_and_last_control_stays_visible() {
        use Control::*;
        let mut bar = Islands::default();
        bar.controls.remove(0);
        bar.set_visible(Media, true);
        assert_eq!(bar.controls, Islands::default().controls);
        for item in [Tray, Network, Volume, Clock, Media] {
            bar.set_visible(item, false);
        }
        assert_eq!(bar.visible_controls().collect::<Vec<_>>(), [Media]);
    }

    #[test]
    fn trial_profile_stays_native_after_reload() {
        let mut c = Config::parse("[islands]\ncontrols = ['clock','media','clock']\n[islands.monitors]\ntest = [10,20]");
        c.desktop_profile(true);
        assert_eq!(c.islands.controls, [Control::Clock, Control::Media]);
        assert_eq!(c.islands.monitors["test"], [10, 20]);
        assert!(!c.general.replace_taskbar && !c.general.own_files && !c.general.own_tasks && !c.general.own_desktop);
        assert!(!c.general.updates && !c.general.win_key && !c.general.find_key);
        let mut saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        saved.desktop_profile(true);
        assert_eq!(c, saved);
    }

    #[test]
    fn round_trip() {
        let mut c = Config::default();
        c.bar.icons.insert("app".into(), "C:\\x.png".into());
        c.weather.town = Some(Town { name: "Łódź".into(), region: "PL".into(), lat: 51.7, lon: 19.4 });
        c.bar.pins = Some(vec!["a".into()]);
        assert!(!Config::parse("[bar]\nall_screens = false").bar.floating_panels);
        c.bar.floating_panels = true;
        assert!(!c.bar.order.contains(&Island::ShowDesktop));
        c.bar.order.push(Island::ShowDesktop);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }

    #[test]
    fn bar_gaps_are_independent_and_old_settings_keep_the_edge_default() {
        let old = Config::parse("[bar]\nwork_area_gap = 19");
        assert_eq!((old.bar.edge_gap, old.bar.work_area_gap), (8, 19));
        let changed = Config::parse("[bar]\nedge_gap = 24\nwork_area_gap = 0");
        assert_eq!((changed.bar.edge_gap, changed.bar.work_area_gap), (24, 0));
        assert_eq!(Config::parse("[bar]\nedge_gap = 240").bar.edge_gap, Bar::GAP_MAX);
    }

    #[test]
    fn tray_pins_keep_their_order_and_their_place_on_the_bar() {
        let mut c = Config::parse("[bar]\norder = [\"status\", \"pill\", \"apps\"]");
        assert!(c.bar.tray_pins.is_empty() && !c.bar.order.contains(&Island::Tray));
        c.bar.toggle_tray_pin("app:chat:1");
        c.bar.toggle_tray_pin("guid:2222");
        assert_eq!(c.bar.tray_pins, ["app:chat:1", "guid:2222"]);
        assert!(c.bar.order.windows(2).any(|pair| pair == [Island::Tray, Island::Status]));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.tray_pins, ["guid:2222"]);
        c.bar.order.rotate_left(1);
        c.bar.toggle_tray_pin("guid:2222");
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.order.last(), Some(&Island::Tray));
        assert_eq!(c.bar.order.iter().filter(|i| **i == Island::Tray).count(), 1);
    }
    #[test]
    fn languages_round_trip() {
        for lang in ["auto", "en", "pl", "ru"] {
            let c = Config::parse(&format!("[general]\nlanguage = \"{lang}\"\n"));
            assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
            assert_eq!(c.general.language, lang);
        }
        assert_eq!(Config::parse("[general]\nlanguage = \"unknown\"\n").general.language, "auto");
    }
    #[test]
    fn one_bad_value_costs_one_value() {
        let c = Config::parse("[look]\ntint = \"lots\"\nglass = \"solid\"\n[general]\nname = \"Ola\"\nsize = \"gigantic\"\n[bar]\norder = [\"cpu\", \"cpu\"]\n");
        assert_eq!((c.look.glass, c.look.tint, c.general.name.as_str(), c.general.size), (Glass::Solid, 0.62, "Ola", Size::Normal));
        for must in [Island::Pill, Island::Apps, Island::Status] {
            assert_eq!(c.bar.order.iter().filter(|i| **i == must).count(), 1);
        }
        assert_eq!(Config::parse("not toml ["), Config::default());
        assert_eq!(Config::parse("[bar]\norder = [\"apps\", \"ai\", \"cpu\", \"status\", \"pill\"]").bar.order, [Island::Apps, Island::Cpu, Island::Status, Island::Pill]);
    }
    #[test]
    fn a_broken_file_is_kept() {
        let p = std::env::temp_dir().join(format!("smooth-{}.toml", std::process::id()));
        std::fs::write(&p, "[look\ntint = 0.5").unwrap();
        assert_eq!(Config::load(&p), Config::default());
        let copy = p.with_extension("broken.toml");
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "[look\ntint = 0.5");
        let _ = (std::fs::remove_file(p), std::fs::remove_file(copy));
    }
    #[test]
    fn values_are_clamped() {
        let c = Config::parse("[look]\ntint = 9.0\naccent = \"red\"\n[alerts]\nseconds = 0\n");
        assert_eq!((c.look.tint, c.look.accent.as_str(), c.alerts.seconds), (0.95, "", 2));
        assert_eq!(Config::parse("[look]\naccent = \"mono\"\nquick_style = 2").look.accent, "mono");
        assert_eq!(Config::parse("[look]\naccent = \"windows\"\n").look.accent, "windows");
    }
}
