//! Native counterpart of transitions.dev "Text states swap".
use crate::state::{Pill, State};
use smooth_core::i18n::tr;
use smooth_platform::media::Player;
use std::time::{Duration, Instant};

const PHASE: Duration = Duration::from_millis(150);
pub const DISTANCE: f32 = 4.0;
pub const BLUR: f32 = 2.0;
type Caption = (String, String);

#[derive(Default)]
pub struct Motion {
    pub expanded: Option<isize>,
    pub offset: f32,
    pub shown: Option<Caption>,
    start: Option<Instant>,
}

pub fn alternate(st: &State) -> Option<&Player> {
    if (st.cfg.islands.auto_hide_media || weather_enabled(st)) && !st.track.as_ref().is_some_and(|t| t.playing) {
        st.players.iter().find(|p| p.playing)
    } else {
        None
    }
}

pub fn weather_enabled(st: &State) -> bool {
    let i = &st.cfg.islands;
    i.enabled && i.dynamic && i.idle_weather
}

pub fn playing_app(st: &State) -> Option<&str> {
    st.track.as_ref().filter(|t| t.playing).map(|t| t.app.as_str())
        .or_else(|| alternate(st).map(|p| p.app.as_str()))
}

pub fn weather_caption(st: &State) -> Caption {
    use crate::views::{bar::degrees, widgets::sky_name};
    let Some(town) = &st.cfg.weather.town else {
        return (tr("Weather").into(), if st.detecting_town { "…" } else { tr("Search for a town") }.into());
    };
    let Some(w) = &st.weather else {
        return (town.name.clone(), if st.weather_failed { tr("Not connected").into() } else { format!("{} …", tr("Weather")) });
    };
    let range = w.days.first().map(|(_, lo, hi, _)| format!("↓ {}   ↑ {}", degrees(st, *lo), degrees(st, *hi)));
    let condition = match (smooth_core::i18n::language_code(), w.sky) {
        ("pt", smooth_core::feeds::Sky::Partly) => if w.day { "Sol e nuvens" } else { "Lua e nuvens" },
        _ => sky_name(w.sky),
    };
    (format!("{}  {}", degrees(st, w.temp), condition), range.unwrap_or_else(|| town.name.clone()))
}

pub fn caption(st: &State) -> Option<Caption> {
    match st.status_event() {
        Pill::Toast => {
            let n = &st.toast.as_ref()?.note;
            Some((if n.app.is_empty() { tr("Notifications").into() } else { n.app.clone() }, if n.title.is_empty() { n.body.clone() } else { n.title.clone() }))
        }
        Pill::Volume => st.device_hint.as_ref().map(|name| (name.clone(), tr("Connected").into())),
        _ => {
            if !st.cfg.islands.visible_controls().any(|c| c == smooth_core::config::Control::Media) {
                return None;
            }
            if let Some(p) = alternate(st) {
                return Some((st.app_name(&p.app), "Playing".into()));
            }
            let t = st.track.as_ref();
            if weather_enabled(st) && !t.is_some_and(|t| t.playing) && (t.is_none() || st.player.expanded.is_none()) {
                return Some(weather_caption(st));
            }
            if st.cfg.islands.auto_hide_media && !t.is_some_and(|t| t.playing) {
                return None;
            }
            let title = t.map_or("No media", |t| &t.title);
            let line = match t {
                Some(t) if t.playing && !t.artist.is_empty() => &t.artist,
                Some(t) if t.playing => "Playing",
                _ => tr("Paused"),
            };
            Some((title.into(), line.into()))
        }
    }
}

// CSS ease-in-out cubic-bezier(.42, 0, .58, 1).
fn ease(x: f32) -> f32 {
    let mut t = x;
    for _ in 0..4 {
        t -= (t * (1.26 + t * (-0.78 + 0.52 * t)) - x) / (1.26 + t * (-1.56 + 1.56 * t));
    }
    t * t * (3.0 - 2.0 * t)
}

impl Motion {
    pub fn update(&mut self, next: Option<Caption>, now: Instant, reduced: bool) -> bool {
        self.offset = 0.0;
        if reduced || self.shown.is_none() || next.is_none() {
            self.start = None;
            self.shown = next;
            return false;
        }
        if self.start.is_none() && self.shown == next {
            return false;
        }
        let elapsed = now.duration_since(*self.start.get_or_insert(now));
        let phase = elapsed.as_secs_f32() / PHASE.as_secs_f32();
        if phase < 1.0 {
            self.offset = -DISTANCE * ease(phase);
        } else {
            // Coalesce rapid changes instead of replaying stale notifications.
            self.shown = next;
            if phase >= 2.0 {
                self.start = None;
                return false;
            }
            self.offset = DISTANCE * (1.0 - ease(phase - 1.0));
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exits_before_entering_and_skips_motion_when_requested() {
        let mut m = Motion::default();
        let now = Instant::now();
        let label = |s: &str| Some((s.to_string(), String::new()));
        assert!(!m.update(label("a"), now, false));
        assert!(m.update(label("b"), now, false));
        assert!(m.update(label("b"), now + PHASE / 2, false));
        assert_eq!((m.shown.clone(), m.offset), (label("a"), -2.0));
        assert!(m.update(label("c"), now + PHASE, false));
        assert_eq!((m.shown.clone(), m.offset), (label("c"), 4.0));
        assert!(!m.update(label("c"), now + PHASE * 2, false));
        assert!(!m.update(label("d"), now + PHASE * 3, true));
        assert_eq!((m.shown, m.offset), (label("d"), 0.0));
    }
}
