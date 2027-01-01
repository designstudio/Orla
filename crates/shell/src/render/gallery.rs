//! Reproduce the GitHub art using the same UI painters as the application.
use super::*;
use smooth_compose::Align;
use std::path::Path;

fn coast(p: &Painter, h: f32) {
    let y = h * 0.5;
    p.fill_gradient(p.area(), 0., &[(0., rgb(0x091c31)), (0.5, rgb(0x143d52)), (1., rgb(0x328d92))], true);
    for ring in (0..14).rev() {
        let r = 88. + ring as f32 * 16.;
        p.circle(939., y - 32., r, rgb(0xffcc8c).alpha(0.032));
    }
    p.circle(939., y - 32., 88., rgb(0xffce8b));
    for (i, color) in [0x61c9c1, 0x328f9b, 0x206e83, 0x185366, 0x0f4056, 0x0b3045].into_iter().enumerate() {
        let k = i as f32;
        let mut edge: Vec<_> = (0..=256)
            .map(|j| {
                let x = j as f32 * 5.;
                let t = x / 137. + k * 0.56;
                (x, y + 40. + k * h * 0.07 + t.sin() * 35. - (x / 85. + k * 0.22).cos() * 12. - (x / 1280.).powi(6) * 99.)
            })
            .collect();
        edge.extend([(1280., h), (0., h)]);
        p.polygon(&edge, 0., rgb(color));
    }
    let top = if h > 500. { 148. } else { y - 115. };
    let tile = |x: f32, y: f32, w, h, r, c| p.fill(rect(84. + x, top + y, w, h), r, rgb(c));
    tile(0., 0., 96., 96., 27., 0x10263b);
    tile(14., 20., 68., 56., 28., 0x65e4d0);
    tile(29., 35., 38., 26., 13., 0x10263b);
    tile(53., 45., 34., 18., 9., 0x10263b);
    tile(58., 48., 24., 11., 5.5, 0xffcb83);
    p.text("Orla", rect(199., top - 14., 380., 110.), Ui::style(88., 650, Color::WHITE, Align::Left));
}

#[test]
#[ignore = "Generates README assets on a Windows desktop"]
fn render_gallery() {
    let _queue = unsafe {
        let _ = RoInitialize(RO_INIT_SINGLETHREADED);
        CreateDispatcherQueueController(DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA }).unwrap()
    };
    let gfx = Gfx::new().unwrap();
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/orla");
    let mut st = demo(true, None, None);
    pick(&mut st, "islands").unwrap();
    st.cfg.islands.apps_anchor = smooth_core::config::Anchor::Left;
    if let Some(t) = &mut st.track {
        t.title = "High Tide".into();
        t.artist = "Orla".into();
    }
    let mut ctx = Ctx { apps: 10, monitor: 1, w: 1120., h: 1080. };
    let row = layout::islands(&st, &gfx.shared, &mut ctx, None);
    for (name, height, scale) in [("banner", 410., 1.5), ("social", 640., 1.)] {
        let (w, h) = ((1280. * scale) as u32, (height * scale) as u32);
        for _ in 0..2 {
            let bgra = gfx
                .offscreen(w, h, scale, |p| {
                    coast(p, height);
                    if name == "social" {
                        p.text("A floating taskbar for Windows 11", rect(86., 248., 650., 52.), Ui::style(29., 500, Color::WHITE, Align::Left));
                    }
                    for (i, place) in &row {
                        let r = place.offset(80., height - ctx.h - 56.);
                        let what = What::Island(*i);
                        glass(p, &st, r, views::glass_radius(&st, 1, &what, r));
                        view(p, &st, ctx, &what, r);
                    }
                })
                .unwrap();
            for key in st.wanted.borrow_mut().drain() {
                let icon = crate::icons::load(&key, None).map(|p| Bitmap::new(p.w, p.h, p.bgra));
                st.icons.borrow_mut().insert(key, icon);
            }
            os::image::save_png(&dir.join(format!("{name}.png")), &Pixels { w, h, bgra }).unwrap();
        }
    }
    if let Some(frames) = std::env::var_os("ORLA_FRAMES") {
        let mut player = demo(true, None, None);
        let list = pick(&mut player, "islands-player").unwrap();
        for n in 0..60 {
            let track = player.track.as_mut().unwrap();
            track.position = 83. + n as f64 / 10.;
            track.at = Instant::now();
            let (w, h, bgra) = paint(&gfx, &player, &list, 1.5).unwrap();
            os::image::save_png(&Path::new(&frames).join(format!("{n:03}.png")), &Pixels { w, h, bgra }).unwrap();
        }
    }
}
