//! Where the islands of one screen go.
use crate::state::State;
use crate::ui::Ctx;
use crate::views::bar;
use smooth_compose::painter::Shared;
use smooth_core::config::{Anchor, Edge, Island};
use smooth_core::layout::{fit_apps, grow, row, Item, Placed};
use smooth_core::{rect, Rect};
use std::cmp::Ordering;

pub const GAP: f32 = 8.0;
pub const MARGIN: f32 = 8.0;
pub fn bar_depth(st: &State) -> f32 {
    (if st.cfg.islands.enabled { 52.0 } else { bar::PILL_H }) + f32::from(st.cfg.bar.edge_gap)
}

/// The full strip that maximised windows leave clear.
pub fn reserved_depth(st: &State) -> f32 {
    bar_depth(st) + f32::from(st.cfg.bar.work_area_gap)
}

/// Places in units of the interface, on a screen of `w`×`h` such units. Fills in `ctx.apps`.
/// `grown`: an island that has turned into a panel of that size; the others make room for it.
pub fn islands(st: &State, sh: &Shared, ctx: &mut Ctx, grown: Option<(Island, (f32, f32))>) -> Vec<(Island, Rect)> {
    if st.cfg.islands.enabled {
        return split(st, sh, ctx);
    }
    let order = &st.cfg.bar.order;
    let mid = order.iter().position(|i| *i == Island::Pill).unwrap_or(0);
    let mut items: Vec<_> = order.iter().map(|i| Item { kind: *i, w: if *i == Island::Apps { 0.0 } else { bar::size(st, sh, *ctx, *i).0 } }).collect();
    // Keep the user's position in the order even when all favourite apps are closed.
    items.retain(|i| i.kind != Island::Tray || i.w > 0.0);
    // The apps take what the others leave.
    let n = st.tasks_on(ctx.monitor).len();
    loop {
        let others: f32 = items.iter().filter(|i| i.kind != Island::Apps).map(|i| i.w + GAP).sum();
        let (least, room) = (10.0 + bar::SLOT, ctx.w - MARGIN * 2.0 - others);
        ctx.apps = fit_apps(n, bar::SLOT, least, room);
        if ctx.apps >= n.min(4) && room >= least {
            break;
        }
        // Too tight: apps matter more than the widgets, and those furthest from the pill go first.
        let far = |i: &Item<Island>| order.iter().position(|o| *o == i.kind).unwrap_or(mid).abs_diff(mid);
        let Some(out) = items.iter().filter(|i| !i.kind.fixed()).max_by_key(|i| far(i)).map(|i| i.kind) else { break };
        items.retain(|i| i.kind != out);
    }
    for i in items.iter_mut().filter(|i| i.kind == Island::Apps) {
        i.w = bar::size(st, sh, *ctx, Island::Apps).0;
    }
    // At the end of the row, the button for the desktop goes to the corner, where Windows has its own. The rest stays in the middle.
    let corner = items.pop_if(|i| i.kind == Island::ShowDesktop).map(|i| Placed { kind: i.kind, x: (ctx.w - MARGIN - i.w).floor(), w: i.w });
    let mut placed = row(&items, ctx.w, GAP);
    let corner = corner.filter(|c| {
        let room = placed.last().is_none_or(|p| p.x + p.w + GAP <= c.x);
        if !room {
            items.push(Item { kind: c.kind, w: c.w });
            placed = row(&items, ctx.w, GAP);
        }
        room
    });
    if let Some((i, s)) = grown {
        // A panel stays over its island, and one from the side opens away from the pill.
        let at = order.iter().position(|o| *o == i).unwrap_or(mid);
        let hold = match at.cmp(&mid) {
            Ordering::Less => 1.0,
            Ordering::Equal => 0.5,
            Ordering::Greater => 0.0,
        };
        placed = grow(&placed, i, s.0, hold, ctx.w, GAP, MARGIN);
    }
    // Like everything next to a panel, it leaves when there is no room for both.
    placed.extend(corner.filter(|c| placed.last().is_none_or(|p| p.x + p.w + GAP <= c.x)));
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    let edge = f32::from(st.cfg.bar.edge_gap) + bar::PILL_H / 2.0;
    let line = if bottom { ctx.h - edge } else { edge };
    let place = |p: Placed<Island>| {
        let rest = if p.kind == Island::Pill { bar::PILL_H } else { bar::H };
        let h = match grown {
            Some((i, s)) if i == p.kind => s.1,
            _ if p.kind == Island::Pill => bar::pill_height(st),
            _ => bar::H,
        };
        // A taller pill, with a notification, keeps to the edge of its neighbours.
        let rest = if p.kind == Island::Pill && h > rest && grown.is_none_or(|g| g.0 != p.kind) { bar::H } else { rest };
        // Panels grow away from the edge.
        (p.kind, rect(p.x, if bottom { line + rest / 2.0 - h } else { line - rest / 2.0 }, p.w, h))
    };
    placed.into_iter().map(place).collect()
}

/// Resolve anchors in screen coordinates. When requests collide, keep an edge
/// island on its edge and move the centered one only as far as necessary.
pub(crate) fn anchored(a: Anchor, b: Anchor, aw: f32, bw: f32, w: f32, left: f32, right: f32) -> (f32, f32) {
    if a > b {
        let (bx, ax) = anchored(b, a, bw, aw, w, left, right);
        return (ax, bx);
    }
    let end = w - right;
    let both = aw + GAP + bw;
    if a == b {
        let x = match a {
            Anchor::Left => left,
            Anchor::Center => ((w - both) / 2.0).min(end - both).max(left),
            Anchor::Right => end - both,
        };
        return (x, x + aw + GAP);
    }
    let ax = if a == Anchor::Center { ((w - aw) / 2.0).min(end - both).max(left) } else { left };
    let bx = if b == Anchor::Center { ((w - bw) / 2.0).max(ax + aw + GAP).min(end - bw) } else { end - bw };
    (ax, bx)
}

/// Match the two end caps independently. Spend spare space on margins last.
fn split(st: &State, sh: &Shared, ctx: &mut Ctx) -> Vec<(Island, Rect)> {
    let cfg = &st.cfg.islands;
    let [apps_anchor,status_anchor] = cfg.positions(st.display_names.get(&ctx.monitor));
    let [left, right] = st.display_names.get(&ctx.monitor)
        .and_then(|name| cfg.monitors.get(name)).copied().unwrap_or([cfg.left, cfg.right]);
    let slot = bar::slot(st, ctx.monitor);
    let n = st.tasks_on(ctx.monitor).len();
    // Fit and position both islands at rest. Hover must never change the
    // overflow threshold, saved margins or the position of a running app.
    let (measured, rh) = bar::size(st, sh, *ctx, Island::Status);
    let open = bar::transport_open(st, *ctx);
    let status = if open { measured - bar::TRANSPORT } else { measured };
    let pad = bar::padding(ctx.w) * 2.0 + slot * if cfg.desktops { 2.0 } else { 1.0 };
    let separation = if status > 0.0 { GAP } else { 0.0 };
    // Margins must give way before they force apps into the overflow menu.
    let available = (ctx.w - status - pad - separation).max(0.0);
    let spare = (available - n as f32 * slot).max(20.0).min((available - slot).max(0.0));
    // A previous drag may have left an inset on the now unused edge.
    let left = if [apps_anchor, status_anchor].contains(&Anchor::Left) { left } else { cfg.left };
    let right = if [apps_anchor, status_anchor].contains(&Anchor::Right) { right } else { cfg.right };
    let total = f32::from(left) + f32::from(right);
    let ratio = (spare / total.max(1.0)).min(1.0);
    let (mut l, mut r) = ((left as f32 * ratio).floor(), (right as f32 * ratio).floor());
    if apps_anchor == Anchor::Center && status > 0.0 {
        let limit = ((ctx.w - pad - n as f32 * slot) / 2.0 - status - separation).floor();
        match status_anchor {
            Anchor::Left => l = l.min(limit.max(cfg.left as f32)),
            Anchor::Right => r = r.min(limit.max(cfg.right as f32)),
            Anchor::Center => {}
        }
    }
    let room = ctx.w - l - r - status - separation;
    // Keep the app strip centered by using its existing overflow menu. On very
    // narrow screens retain four useful slots before allowing a lateral shift.
    let room = if status > 0.0 && apps_anchor == Anchor::Center && status_anchor != Anchor::Center {
        let occupied = if status_anchor == Anchor::Right { r } else { l };
        let centered = ctx.w - 2.0 * (occupied + status + GAP);
        room.min(centered.max(pad + 4.0 * slot))
    } else {
        room
    };
    ctx.apps = fit_apps(n, slot, pad, room);
    let (apps, lh) = bar::size(st, sh, *ctx, Island::Apps);
    let (ax, bx) = anchored(apps_anchor, status_anchor, apps, status, ctx.w, l, r);
    let gap = f32::from(st.cfg.bar.edge_gap);
    let y = |h| if st.cfg.bar.edge == Edge::Bottom { ctx.h - gap - h } else { gap };
    if status == 0.0 {
        let end = ctx.w - r - apps;
        let x = match apps_anchor {
            Anchor::Left => l,
            Anchor::Center => ((ctx.w - apps) / 2.0).min(end).max(l),
            Anchor::Right => end,
        };
        return vec![(Island::Apps, rect(x, y(lh), apps, lh))];
    }
    let limit = if ax < bx { ax + apps + GAP } else { 0.0 };
    let first = cfg.visible_controls().next() == Some(smooth_core::config::Control::Media);
    let extra = if open && first && bx - limit >= bar::TRANSPORT { bar::TRANSPORT } else { 0.0 };
    vec![
        (Island::Apps, rect(ax, y(lh), apps, lh)),
        (Island::Status, rect(bx - extra, y(rh), status + extra, rh)),
    ]
}

/// Keep the whole row clear, even when a notification makes the pill taller.
pub fn popover(st: &State, ctx: Ctx, from: Rect, size: (f32, f32)) -> Rect {
    let gap = if st.cfg.bar.magnify { 16.0 } else { 10.0 };
    let inset = if st.cfg.islands.enabled { bar_depth(st) } else { f32::from(st.cfg.bar.edge_gap) + bar::pill_height(st) } + gap;
    let w = size.0.min((ctx.w - 2.0 * MARGIN).max(1.0));
    let h = size.1.min((ctx.h - inset - MARGIN).max(1.0));
    let x = (from.cx() - w / 2.0).clamp(MARGIN, (ctx.w - w - MARGIN).max(MARGIN));
    let y = if st.cfg.bar.edge == Edge::Bottom { ctx.h - inset - h } else { inset };
    rect(x, y, w, h)
}

pub fn banner_rect(st: &State, ctx: Ctx, status: Option<Rect>, index: usize) -> Option<Rect> {
    let (w,h) = crate::views::home::banner_size(ctx);
    let end = (ctx.w - w - MARGIN).max(MARGIN);
    let x = status.map_or(end, |r| (r.right() - w).clamp(MARGIN, end));
    let inset = bar_depth(st) + 10.0 + index as f32 * (h + GAP);
    let y = if st.cfg.bar.edge == Edge::Bottom { ctx.h - inset - h } else { inset };
    (y >= MARGIN && y + h <= ctx.h - MARGIN).then_some(rect(x, y, w, h))
}

/// One shared anchor, two independently clipped surfaces. Reserve room for at
/// least one notification on short displays, then scroll the calendar if needed.
pub fn center_stack(st: &State, ctx: Ctx, from: Rect) -> (Rect, Option<Rect>) {
    use crate::views::home;
    let (w, calendar) = home::calendar_size(st, ctx);
    if !st.cfg.home.notifications {
        return (popover(st, ctx, from, (w, calendar)), None);
    }
    let notes = home::notifications_size(st, ctx).1;
    let bounds = popover(st, ctx, from, (w, calendar + GAP + notes));
    let available = bounds.h - GAP;
    let min_notes = notes.min(156.0).min(available * 0.5);
    let h = calendar.min(available - min_notes);
    let lower = rect(bounds.x, bounds.bottom() - h, bounds.w, h);
    let upper = rect(bounds.x, bounds.y, bounds.w, available - h);
    (lower, Some(upper))
}

/// A panel of size `s` that floats next to `from`, away from the edge.
pub fn above(st: &State, ctx: Ctx, from: Rect, s: (f32, f32), gap: f32) -> Rect {
    let x = (from.cx() - s.0 / 2.0).clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN));
    let depth = bar_depth(st);
    let bottom = ctx.h - depth;
    let y = if st.cfg.bar.edge == Edge::Bottom { from.y.min(bottom + 3.0) - gap - s.1 } else { from.bottom().max(depth - 3.0) + gap };
    rect(x, y.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
/// A menu at a point: beside the pointer, or next to the bar, never off the screen.
pub fn at(st: &State, ctx: Ctx, x: f32, y: f32, s: (f32, f32)) -> Rect {
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    let depth = reserved_depth(st);
    if if bottom { y > ctx.h - depth } else { y < depth } {
        return above(st, ctx, rect(x, if bottom { ctx.h - depth } else { depth }, 0.0, 0.0), s, 4.0);
    }
    let top = if y + s.1 > ctx.h - MARGIN { y - s.1 } else { y };
    rect(x.clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN)), top.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
pub fn middle(ctx: Ctx, s: (f32, f32)) -> Rect {
    rect(((ctx.w - s.0) / 2.0).round(), ((ctx.h - s.1) / 2.0 - 12.0).max(MARGIN).round(), s.0, s.1)
}

/// The quick search: its line stays where it is while the list under it grows.
pub fn upper(ctx: Ctx, s: (f32, f32)) -> Rect {
    let y = (ctx.h * 0.2).min(ctx.h - s.1 - MARGIN).max(MARGIN);
    rect(((ctx.w - s.0) / 2.0).round(), y.round(), s.0, s.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_compose::Gfx;
    fn screen(w: f32, h: f32) -> (Ctx, State) {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        (Ctx { apps: 0, monitor: 0, w, h }, State::new(Default::default(), look))
    }
    fn shared() -> Shared {
        Gfx::fonts().unwrap()
    }
    #[test]
    fn center_keeps_history_above_agenda_and_off_the_bar() {
        let (mut ctx, mut st) = screen(800.0, 600.0);
        st.cfg.desktop_profile(false);
        st.month = true;
        let from = rect(760.0, 0.0, 40.0, 48.0);
        for edge in [Edge::Top, Edge::Bottom] {
            st.cfg.bar.edge = edge;
            for h in [420.0, 600.0, 720.0, 1080.0] {
                ctx.h = h;
                let (cal, notes) = center_stack(&st, ctx, from);
                let n = notes.unwrap();
                assert_eq!((n.x,n.w), (cal.x,cal.w));
                assert_eq!(n.bottom() + GAP, cal.y);
                assert!(n.y >= MARGIN && cal.bottom() <= h - MARGIN && cal.right() <= ctx.w - MARGIN);
                assert!(n.h >= 100.0 && cal.h > 0.0);
                if edge == Edge::Bottom { assert!(cal.bottom() < h - bar_depth(&st)); }
                else { assert!(n.y > bar_depth(&st)); }
            }
        }
        st.cfg.home.notifications = false;
        assert!(center_stack(&st, ctx, from).1.is_none());
    }

    #[test]
    fn anchors_never_overlap_and_center_on_the_monitor() {
        use Anchor::*;
        for w in [808.0, 1215.0, 1920.0] {
            for a in [Left, Center, Right] {
                for b in [Left, Center, Right] {
                    let (x, y) = anchored(a, b, 430.0, 350.0, w, 12.0, 8.0);
                    assert!(x >= 12.0 && y >= 12.0 && x + 430.0 <= w - 8.0 && y + 350.0 <= w - 8.0);
                    assert!(x + 430.0 + GAP <= y || y + 350.0 + GAP <= x);
                    if a == Center && b == Right && w >= 1215.0 { assert_eq!(x + 215.0, w / 2.0); }
                }
            }
        }
    }

    #[test]
    fn old_drag_margins_cannot_collapse_the_app_strip() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        st.cfg = smooth_core::config::Config::desktop_defaults();
        st.cfg.desktop_profile(false);
        st.tasks.resize(9, Default::default());
        st.display_names.insert(0, "main".into());
        st.cfg.islands.monitors.insert("main".into(), [869, 584]);
        st.cfg.islands.apps_anchor = Anchor::Left;
        let row = islands(&st, &sh, &mut ctx, None);
        assert_eq!(ctx.apps, 9);
        assert!(row[0].1.right() + GAP <= row[1].1.x);
        st.cfg.islands.apps_anchor = Anchor::Center;
        st.cfg.islands.monitors.insert("main".into(), [869, 584]);
        let row = islands(&st, &sh, &mut ctx, None);
        assert_eq!(row[0].1.cx(), 960.0);
        assert_eq!(ctx.apps, 9);
    }

    #[test]
    fn mixed_dpi_monitors_keep_independent_margins_and_clearance() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        st.cfg = smooth_core::config::Config::desktop_defaults();
        st.cfg.desktop_profile(false);
        st.cfg.islands.desktops = true;
        st.cfg.islands.apps_anchor = Anchor::Left;
        st.tasks.resize(5, Default::default());
        for (id, width, height, dpi, margin) in [(1, 1920., 1080., 1., 12), (2, 2560., 1440., 1.25, 32), (3, 2160., 3840., 1.5, 44), (4, 3840., 2160., 2., 58)] {
            st.display_names.insert(id, id.to_string());
            st.cfg.islands.monitors.insert(id.to_string(), [margin, 10]);
            ctx.monitor = id;
            ctx.w = width / dpi;
            ctx.h = height / dpi;
            let row = islands(&st, &sh, &mut ctx, None);
            assert_eq!(row[0].1.x, margin as f32);
            assert!(row[0].1.right() + GAP <= row[1].1.x);
            assert!(row.iter().all(|(_, r)| r.bottom() * dpi <= height && r.right() * dpi <= width));
        }
    }

    #[test]
    fn split_scales_and_preserves_space_for_overflow() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1215.0, 800.0);
        st.cfg = smooth_core::config::Config::desktop_defaults();
        st.cfg.desktop_profile(true);
        st.tasks = (0..9).map(|i| smooth_core::tasks::Task { id: i.to_string(), ..Default::default() }).collect();
        let row = islands(&st, &sh, &mut ctx, None);
        assert_eq!(row[0], (Island::Apps, rect(360.5, 745.0, 494.0, 52.0)));
        assert_eq!(row[1].1.right(), 1207.0);
        let nine = st.tasks.clone();
        st.tasks.resize(90, Default::default());
        let overflowing = islands(&st, &sh, &mut ctx, None);
        assert_eq!(overflowing[0].1.cx(), ctx.w / 2.0);
        assert_eq!(ctx.apps, 9); // Nine visible apps plus the overflow button now fit.
        assert!(overflowing[0].1.right() + GAP <= overflowing[1].1.x);
        st.tasks = nine;
        st.cfg.islands.apps_anchor = Anchor::Left;
        st.display_names.insert(0, "other".into());
        st.cfg.islands.monitors.insert("other".into(), [44, 29]);
        let row = islands(&st, &sh, &mut ctx, None);
        assert_eq!((row[0].1.x, row[1].1.right()), (44.0, 1186.0));
        st.tasks.resize(90, Default::default());
        for dpi in [1.0, 1.25, 1.5, 2.0] {
            for width in [640.0, 1080.0, 1366.0, 1920.0, 3840.0] {
                for edge in [Edge::Top, Edge::Bottom] {
                    ctx.w = width / dpi;
                    st.cfg.bar.edge = edge;
                    let row = islands(&st, &sh, &mut ctx, None);
                    assert_eq!(row.len(), 2);
                    assert!(row[0].1.right() + GAP <= row[1].1.x, "{row:?} at {}", ctx.w);
                    assert!(row.iter().all(|(_, r)| r.x >= 0.0 && r.right() <= ctx.w && r.y >= 0.0 && r.bottom() <= ctx.h));
                    assert!(ctx.apps < st.tasks.len());
                }
            }
        }
    }

    #[test]
    fn tray_only_takes_space_for_visible_pins() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        let original = islands(&st, &sh, &mut ctx, None);
        st.cfg.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(islands(&st, &sh, &mut ctx, None), original);
        let mut icon = smooth_platform::tray::Icon::default();
        icon.pin_key = "app:chat:1".into();
        icon.image = Some(smooth_platform::image::Pixels { w: 1, h: 1, bgra: vec![255; 4] }.into());
        st.tray.push(icon);
        let shown = islands(&st, &sh, &mut ctx, None);
        assert!(shown.iter().any(|(i, r)| *i == Island::Tray && r.w > 0.0));
        st.tray[0].hidden = true;
        assert_eq!(islands(&st, &sh, &mut ctx, None), original);
        st.tray[0].hidden = false;
        assert_eq!(islands(&st, &sh, &mut ctx, None), shown);
        for i in 2..=30 {
            let mut other = st.tray[0].clone();
            other.pin_key = format!("app:chat:{i}");
            st.cfg.bar.toggle_tray_pin(&other.pin_key);
            st.tray.push(other);
        }
        let width = bar::size(&st, &sh, ctx, Island::Tray).0;
        assert!(width > 42.0 && width <= ctx.w * 0.2);
    }

    #[test]
    fn neighbours_make_room_for_an_open_panel() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (2560.0, 1440.0), (1366.0, 768.0), (1080.0, 1920.0)] {
            for grown in [None, Some((Island::Pill, (456.0, 700.0))), Some((Island::Status, (384.0, 500.0)))] {
                let (mut ctx, st) = screen(w, h);
                let v = islands(&st, &sh, &mut ctx, grown);
                assert!(v.iter().any(|i| i.0 == Island::Pill));
                if let Some((i, s)) = grown {
                    let r = v.iter().find(|x| x.0 == i).unwrap().1;
                    assert_eq!((r.w, r.h), s);
                }
                for (i, r) in &v {
                    assert!(r.x >= 0.0 && r.right() <= w && r.y >= 0.0 && r.bottom() <= h, "{i:?} {r:?} on {w}x{h}");
                }
            }
        }
    }
    #[test]
    fn popovers_clear_the_bar_on_both_edges() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (1366.0, 768.0), (800.0, 600.0), (540.0, 960.0)] {
            let (mut ctx, mut st) = screen(w, h);
            for edge in [Edge::Bottom, Edge::Top] {
                st.cfg.bar.edge = edge;
                let row = islands(&st, &sh, &mut ctx, None);
                for (_, from) in &row {
                    for size in [(640.0, 740.0), (800.0, 478.0), (384.0, 500.0)] {
                        let r = popover(&st, ctx, *from, size);
                        assert!(r.x >= MARGIN && r.right() <= w - MARGIN && r.y >= MARGIN && r.bottom() <= h - MARGIN, "{r:?} on {w}x{h}");
                        for (_, island) in &row {
                            match edge {
                                Edge::Bottom => assert!(r.bottom() + 10.0 <= island.y),
                                Edge::Top => assert!(r.y >= island.bottom() + 10.0),
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn start_and_search_share_an_anchor() {
        let (ctx, mut st) = screen(1920.0, 1080.0);
        st.cfg.bar.magnify = false;
        let button = rect(902.0, 1033.0, 36.0, 32.0);
        for size in [(640.0, 615.0), (800.0, 478.0)] {
            let r = popover(&st, ctx, button, size);
            assert_eq!((r.w, r.h), size);
            assert_eq!(r.cx(), button.cx());
            assert_eq!(r.bottom(), ctx.h - MARGIN - bar::PILL_H - 10.0);
        }
    }
    #[test]
    fn the_button_for_the_desktop_goes_to_the_corner() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1536.4, 864.0);
        let before = islands(&st, &sh, &mut ctx, None);
        st.cfg.bar.order.push(Island::ShowDesktop);
        let mut after = islands(&st, &sh, &mut ctx, None);
        let (i, r) = after.pop().unwrap();
        assert_eq!((i, r.w, r.h), (Island::ShowDesktop, bar::H, bar::H));
        assert!((ctx.w - MARGIN - 1.0..=ctx.w - MARGIN).contains(&r.right()));
        assert_eq!(after, before, "the others do not make room for it");
        // It gives way to a panel that needs its place.
        for (w, stays) in [(300.0, true), (1500.0, false)] {
            let v = islands(&st, &sh, &mut ctx, Some((Island::Pill, (w, 500.0))));
            assert_eq!(v.iter().any(|(i, _)| *i == Island::ShowDesktop), stays);
        }
        // Anywhere else, and without room to stand apart, it is one of the row.
        st.cfg.bar.order.rotate_right(1);
        let v = islands(&st, &sh, &mut ctx, None);
        assert_eq!((v[0].0, v[0].1.right() + GAP), (Island::ShowDesktop, v[1].1.x));
        st.cfg.bar.order.rotate_left(1);
        let w = before.last().unwrap().1.right() - before[0].1.x + 2.0 * MARGIN + GAP + bar::H;
        let v = islands(&st, &sh, &mut screen(w, 864.0).0, None);
        assert_eq!(v[v.len() - 2].1.right() + GAP, v[v.len() - 1].1.x);
    }
    #[test]
    fn a_full_bar_gives_up_widgets_before_apps() {
        let sh = shared();
        let mut st = screen(0.0, 0.0).1;
        // One that may stand apart from the row has a test of its own.
        st.cfg.bar.order = Island::ALL.iter().copied().filter(|i| *i != Island::ShowDesktop).collect();
        for w in [1920.0, 1366.0, 1080.0, 800.0] {
            let mut ctx = screen(w, 900.0).0;
            let v = islands(&st, &sh, &mut ctx, None);
            for must in [Island::Pill, Island::Status, Island::Apps] {
                assert!(v.iter().any(|i| i.0 == must), "{must:?} on {w}");
            }
            let (first, last) = (v[0].1, v[v.len() - 1].1);
            assert!(first.x >= MARGIN && (first.x - (w - last.right())).abs() <= 1.0, "{first:?} {last:?} on {w}");
        }
    }
    #[test]
    fn the_quick_search_keeps_its_line_in_place() {
        let ctx = screen(1920.0, 1080.0).0;
        let (line, list) = (upper(ctx, (680.0, 60.0)), upper(ctx, (680.0, 520.0)));
        assert_eq!((line.x, line.y), (list.x, list.y));
        let r = upper(screen(1024.0, 560.0).0, (680.0, 520.0));
        assert!(r.y >= MARGIN && r.bottom() <= 560.0);
    }
    #[test]
    fn panels_and_menus_stay_on_the_screen() {
        let (ctx, st) = screen(1366.0, 768.0);
        for x in [0.0, 700.0, 1366.0] {
            let r = above(&st, ctx, rect(x, 720.0, 40.0, 40.0), (400.0, 600.0), 10.0);
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.y >= MARGIN && r.bottom() < 720.0);
            let r = at(&st, ctx, x, 767.0, (200.0, 300.0));
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.bottom() <= ctx.h);
        }
    }
}
