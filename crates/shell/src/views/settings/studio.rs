//! The top strip is fixed. Controls scroll independently below it.
use super::*;
use crate::views::bar;
use smooth_core::color::rgb;

fn scope(ui: &Ui) -> Option<String> {
    ui.st.display_names.get(&ui.ctx.monitor).filter(|d| ui.st.cfg.islands.finishes.contains_key(*d)).cloned()
}
fn change(display: Option<String>, apply: impl Fn(&mut Finish) + 'static) -> Act {
    Act::Set(Rc::new(move |c| apply(c.islands.edit_finish(display.as_ref()))))
}

pub(super) fn preview(ui: &mut Ui, head: Rect, a: &mut Rect) {
    let st = ui.st;
    let id = ui.ctx.monitor;
    let cfg = &st.cfg.islands;
    let [apps_anchor, status_anchor] = cfg.positions(st.display_names.get(&id));
    let f = st.finish(id);
    if let Some(display) = st.display_names.get(&id).cloned() {
        let own = cfg.finishes.contains_key(&display);
        let r = rect(head.right() - 210.0, head.y, 198.0, head.h);
        ui.right(tr("This monitor only"), rect(r.x, r.y, r.w - 56.0, r.h), 12.0, 500, ui.c.dim);
        ui.toggle(
            r,
            2.0,
            12.0,
            own,
            tr("This monitor only"),
            Act::Set(Rc::new(move |c| {
                if own {
                    c.islands.finishes.remove(&display);
                    c.islands.anchors.remove(&display);
                    c.islands.monitors.remove(&display);
                } else {
                    c.islands.finishes.insert(display.clone(), c.islands.finish);
                    c.islands.anchors.insert(display.clone(), [c.islands.apps_anchor, c.islands.status_anchor]);
                }
            })),
        );
    }

    let stage = a.cut_top(116.0);
    let [left, right] = st.display_names.get(&id).and_then(|d| cfg.monitors.get(d)).copied().unwrap_or([cfg.left, cfg.right]);
    let c = ui.c;
    // Sample the same scene beneath each glass surface, softening only its interior.
    let scene = |r: Rect, radius: f32, blur: f32| {
        let colors = [0x173653, 0x297686, 0x81c5b2, 0x428e9a, 0x244663, 0x647597, 0xe8ac96, 0x716398, 0x382c68];
        let sample = |x: f32| {
            let pos = (x / stage.w).clamp(0.0, 1.0) * 8.0;
            let k = (pos as usize).min(7);
            rgb(colors[k]).mix(rgb(colors[k + 1]), pos - k as f32)
        };
        let stops: [_; 33] = std::array::from_fn(|i| {
            let t = i as f32 / 32.0;
            let x = r.x - stage.x + t * r.w;
            let soft = sample(x - blur * 2.0).mix(sample(x + blur * 2.0), 0.5);
            (t, sample(x).mix(soft, 0.65))
        });
        ui.p.fill_gradient(r, radius, &stops, true);
        ui.p.fill_gradient(r, radius, &[(0.0, rgb(0xffffff).alpha(0.08)), (1.0, rgb(0x10213d).alpha(0.42))], false);
    };
    scene(stage, 17.0, 0.0);
    let slot = bar::slot(st, id);
    let icon = st.cfg.bar.icon_size;
    let status_w = 202.0;
    let n = (((stage.w - status_w - 90.0) / slot).floor() as usize).clamp(1, 5);
    let app_w = slot * n as f32 + 22.0;
    let spare = (stage.w - app_w - status_w - 12.0).max(0.0);
    let margin = |v: u16| (14.0 + v as f32 * 0.45).min(spare * 0.5);
    let (ax, sx) = crate::layout::anchored(apps_anchor, status_anchor, app_w, status_w, stage.w, margin(left), margin(right));
    let offset = (st.cfg.bar.edge_gap as f32 * 0.5).min(14.0);
    let y = stage.cy() + if st.cfg.bar.edge == Edge::Bottom { 10.0 - offset } else { offset - 10.0 };
    let apps = rect(stage.x + ax, y - 26.0, app_w, 52.0);
    let status = rect(stage.x + sx, y - 24.0, status_w, 48.0);
    for (r, right) in [(apps, false), (status, true)] {
        let p = f.palette(c, right);
        let radius = f.corner(right);
        if f.shadows {
            for i in 1..=10 {
                let g = i as f32;
                ui.p.stroke(r.inset(-g, -g).offset(0.0, 1.0), radius + g, 1.5, rgb(f.shadow_rgb).alpha((1.0 - g / 11.0).powi(2) * 0.0036 * f.shadow_level as f32));
            }
        }
        if st.cfg.look.glass == Glass::Solid || !st.look.transparency {
            ui.p.fill(r, radius, p.solid);
        } else {
            scene(r, radius, f.blur as f32);
            ui.p.fill_gradient(r, radius, &[(0.0, p.tint.0), (1.0, p.tint.1)], false);
        }
        ui.p.stroke(r, radius, 1.0, p.rim);
    }
    for k in 0..n {
        let x = apps.x + 11.0 + (k as f32 + 0.5) * slot;
        let r = rect(x - icon / 2.0, y - icon / 2.0 - 1.0, icon, icon);
        let start = if st.cfg.bar.start_on_left { 0 } else { n - 1 };
        if k == start {
            draw_sprite(ui.p, &c, &Drawn::Windows, r);
            continue;
        }
        let index = if k > start { k - 1 } else { k };
        let task = st.tasks.get(index);
        let b = task.and_then(|t| st.icon(st.cfg.bar.icons.get(&t.id).unwrap_or(&t.id)));
        if let Some(b) = b {
            ui.p.image(&b, r, 0.0, 1.0);
        } else {
            ui.p.fill(r, icon * 0.28, rgb([0x3974db, 0x8655be, 0x247f75, 0xc75d43][index % 4]));
            ui.p.icon([g::GLOBE, g::PLAY, g::BELL, g::BRUSH][index % 4], r, icon * 0.58, smooth_core::color::Color::WHITE);
        }
        let w = bar::indicator(f, index == 0);
        if w > 0.0 {
            ui.p.fill(rect(x - w / 2.0, apps.bottom() - 9.0, w, 3.4), 1.7, if index == 0 { c.accent } else { c.faint });
        }
        if index == 1 {
            if let Some((at, draw)) = bar::badge(f, r.offset(0.0, -apps.y), 3) {
                draw_sprite(ui.p, &c, &draw, at.offset(0.0, apps.y));
            }
        }
    }
    let pill = rect(status.x + 4.0, y - 20.0, 79.0, 40.0);
    ui.p.stroke(pill, 20.0, 1.0, c.text.alpha(0.24));
    ui.p.icon(g::SUN, rect(pill.x + 9.0, y - 12.0, 23.0, 24.0), 16.0, c.text);
    let temp = st.weather.as_ref().map_or(23.0, |w| w.temp);
    ui.center(&bar::degrees(st, temp), rect(pill.x + 31.0, y - 12.0, 39.0, 24.0), 13.0, 600, c.text);
    ui.p.icon(g::UP, rect(status.x + 87.0, y - 12.0, 22.0, 24.0), 11.0, c.text);
    ui.p.icon(bar::volume_glyph(st), rect(status.x + 111.0, y - 12.0, 22.0, 24.0), 15.0, c.text);
    ui.center(&st.clock(st.now.rem_euclid(1440)), rect(status.x + 133.0, y - 12.0, 58.0, 24.0), 11.0, 600, c.text);
    a.cut_top(12.0);
    let tabs = [tr("Glass"), tr("Colours"), tr("Apps"), tr("Position"), tr("Profiles")];
    let actions = tabs.iter().enumerate().map(|(idx, t)| (t.to_string(), st.studio == idx as u8, Act::Studio(idx as u8))).collect::<Vec<_>>();
    ui.segments(a.cut_top(36.0), &actions);
    a.cut_top(9.0);
}

fn slider(l: &mut List, label: &str, field: DesignSetting, value: u16, min: u16, max: u16, suffix: &str, display: Option<String>) {
    let Some(mut q) = l.row(label, "", 295.0) else { return };
    let number = q.cut_right(67.0);
    let r = rect(q.right() - 220.0, q.cy() - 14.0, 215.0, 28.0);
    let v = (value.saturating_sub(min)) as f32 / (max - min) as f32;
    l.ui.slider(r, v, None, label, Slide::Finish(field, display));
    l.ui.right(&format!("{value}{suffix}"), number.inset(6.0, 0.0), 12.5, 600, l.ui.c.text);
}

fn colours(l: &mut List, label: &str, which: u8, selected: Option<u32>, display: Option<String>) {
    let Some(mut q) = l.row(label, "", 325.0) else { return };
    let choices =
        [None, Some(if which == 2 { 0x082734 } else { 0x25364a }), Some(0x176b78), Some(0x36714d), Some(0x305695), Some(if which == 2 { 0x311f58 } else { 0x6945aa }), Some(0xb64d74), Some(0xb66632)];
    for (r, choice) in q.cut_right(316.0).columns(choices.len(), 2.0).into_iter().zip(choices) {
        let c = l.ui.c;
        let col = choice.map(rgb).unwrap_or(if which == 2 { rgb(0) } else { c.well });
        l.ui.p.circle(r.cx(), r.cy(), 12.0, col);
        l.ui.p.stroke(r.center(24.0, 24.0), 12.0, 1.0, c.line);
        if choice.is_none() && which != 2 {
            l.ui.p.icon(g::BRUSH, r, 12.0, c.text);
        }
        let on = selected == choice;
        if on {
            l.ui.p.stroke(r.center(31.0, 31.0), 15.5, 2.0, c.text);
        }
        let text = choice.map_or_else(|| tr("Automatic").to_string(), |n| format!("#{n:06X}"));
        let s = l.ui.spot(
            r.center(35.0, 35.0),
            &format!("{label} · {text}"),
            17.5,
            change(display.clone(), move |f| match which {
                0 => f.apps_rgb = choice,
                1 => f.status_rgb = choice,
                _ => {
                    f.shadow_rgb = choice.unwrap_or(0);
                    f.shadows = true;
                    if f.shadow_level == 0 {
                        f.shadow_level = 45;
                    }
                }
            }),
        );
        s.role = Role::Radio(on);
        s.tip = Some(text);
    }
}

pub(super) fn controls(l: &mut List) {
    use DesignSetting::*;
    let st = l.ui.st;
    let i = &st.cfg.islands;
    let id = l.ui.ctx.monitor;
    let f = st.finish(id);
    let d = scope(l.ui);
    let set = |k: u8| change(d.clone(), move |f| f.indicator = k);
    match st.studio {
        0 => {
            slider(l, tr("Opacity"), Opacity, f.opacity.unwrap_or((st.cfg.look.tint * 100.0).round() as u8) as u16, 30, 95, "%", d.clone());
            slider(l, tr("Extra blur"), Blur, f.blur as u16, 0, 24, "", d.clone());
            slider(l, tr("App corners"), AppsRadius, f.radius as u16, 0, 26, "", d.clone());
            slider(l, tr("Status corners"), StatusRadius, f.corner(true) as u16, 0, 24, "", d.clone());
            slider(l, tr("Shadow"), Shadow, if f.shadows { f.shadow_level as u16 } else { 0 }, 0, 100, "%", d.clone());
            l.button(
                tr("Glass"),
                "",
                tr("Reset"),
                change(d, |f| {
                    f.radius = 26;
                    f.status_radius = None;
                    f.blur = 0;
                    f.opacity = None;
                    f.shadows = false;
                }),
            );
        }
        1 => {
            colours(l, tr("Apps"), 0, f.apps_rgb, d.clone());
            colours(l, tr("Clock and status"), 1, f.status_rgb, d.clone());
            colours(l, tr("Shadow"), 2, Some(f.shadow_rgb).filter(|x| *x != 0), d.clone());
            l.button(
                tr("Colours"),
                "",
                tr("Reset"),
                change(d, |f| {
                    f.apps_rgb = None;
                    f.status_rgb = None;
                    f.shadow_rgb = 0;
                }),
            );
        }
        2 => {
            l.choose(
                tr("Activity"),
                "",
                &[("Auto".into(), f.indicator == 0, set(0)), (tr("Dot").into(), f.indicator == 1, set(1)), (tr("Line").into(), f.indicator == 2, set(2)), (tr("Off").into(), f.indicator == 3, set(3))],
            );
            let badges = [tr("Number"), tr("Dot"), tr("Off")]
                .into_iter()
                .enumerate()
                .map(|(k, s)| (s.to_owned(), k as u8 == f.badge_style, change(d.clone(), move |f| f.badge_style = k as u8)))
                .collect::<Vec<_>>();
            l.choose(tr("Badges"), "", &badges);
            l.choose(
                tr("Badge position"),
                "",
                &[(tr("Left").into(), f.badge_left, change(d.clone(), |f| f.badge_left = true)), (tr("Right").into(), !f.badge_left, change(d.clone(), |f| f.badge_left = false))],
            );
            slider(l, tr("Icon spacing"), Gap, f.gap as u16, 6, 36, "", d.clone());
            slider(l, tr("Title speed"), Rate, f.scroll_rate as u16, 16, 64, " px/s", d);
        }
        3 => {
            let monitor = st.display_names.get(&id).filter(|name| d.is_some() || i.monitors.contains_key(*name)).cloned();
            let [left, right] = monitor.as_ref().and_then(|name| i.monitors.get(name)).copied().unwrap_or([i.left, i.right]);
            let anchors = i.positions(d.as_ref());
            for (idx, label) in [tr("Apps"), tr("Clock and status")].into_iter().enumerate() {
                let options = [(tr("Left"), Anchor::Left), (tr("Center"), Anchor::Center), (tr("Right"), Anchor::Right)]
                    .into_iter()
                    .map(|(text, anchor)| {
                        let key = d.clone();
                        let set = Act::Set(Rc::new(move |c| {
                            let i = &mut c.islands;
                            if let Some(name) = &key {
                                i.anchors.entry(name.clone()).or_insert([i.apps_anchor, i.status_anchor])[idx] = anchor;
                            } else if idx == 0 {
                                i.apps_anchor = anchor;
                            } else {
                                i.status_anchor = anchor;
                            }
                        }));
                        (text.into(), anchor == anchors[idx], set)
                    })
                    .collect::<Vec<_>>();
                l.choose(label, "", &options);
            }
            slider(l, tr("Left"), Left, left, 0, 96, "", monitor.clone());
            slider(l, tr("Right"), Right, right, 0, 96, "", monitor.clone());
            if d.is_none() {
                l.gap_slider(tr("Bar gaps"), st.cfg.bar.edge_gap, Slide::EdgeGap);
            }
            l.button(
                tr("Position"),
                "",
                tr("Reset"),
                Act::Set(Rc::new(move |c| {
                    if let Some(key) = &monitor {
                        c.islands.monitors.remove(key);
                    } else {
                        c.islands.left = 12;
                        c.islands.right = 8;
                    }
                    if let Some(name) = &d {
                        c.islands.anchors.insert(name.clone(), [c.islands.apps_anchor, c.islands.status_anchor]);
                    } else {
                        c.bar.edge_gap = 3;
                        c.islands.apps_anchor = Anchor::Center;
                        c.islands.status_anchor = Anchor::Right;
                    }
                })),
            );
        }
        _ => {
            for (k, name) in ["Smooth", "Laguna", "Grafite", "Aurora"].into_iter().enumerate() {
                let style = Finish::preset(k);
                if let Some(mut r) = l.row(name, "", 260.0) {
                    let b = r.cut_right(102.0).center(96.0, 32.0);
                    l.ui.button(b, None, if style == f { tr("Done") } else { tr("Choose") }, Kind::Normal, change(d.clone(), move |f| *f = style)).detail = name.into();
                    for (j, col) in [style.apps_rgb.unwrap_or(0x425567), style.status_rgb.unwrap_or(0x323f50), style.shadow_rgb].into_iter().enumerate() {
                        l.ui.p.circle(r.right() - 36.0 - j as f32 * 20.0, r.cy(), 9.0, rgb(col));
                    }
                }
            }
            l.button(tr("Import style"), "", "JSON ↓", Act::StyleFile(false, d.clone()));
            l.button(tr("Export style"), "", "JSON ↑", Act::StyleFile(true, d));
        }
    }
}
