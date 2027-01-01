//! Windows smoke test. Creates only an idle render session for this executable.
use smooth_platform::{audio, util};
use std::{
    sync::{mpsc, Arc},
    time::Duration,
};
use windows::{
    core::Result,
    Win32::{Media::Audio::*, System::Com::*},
};

fn main() -> Result<()> {
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let device = devices.GetDefaultAudioEndpoint(eRender, eMultimedia)?;
        let client: IAudioClient = device.Activate(CLSCTX_ALL, None)?;
        let format = client.GetMixFormat()?;
        let result = client.Initialize(AUDCLNT_SHAREMODE_SHARED, 0, 2_000_000, 0, format, None);
        CoTaskMemFree(Some(format as _));
        result?;
        let volume: ISimpleAudioVolume = client.GetService()?;
        let original = (volume.GetMasterVolume()?, volume.GetMute()?);
        let exe = util::process_path(std::process::id()).unwrap();
        let (tx, rx) = mpsc::channel();
        let commands = audio::start_with_levels(
            Arc::new(|_| {}),
            Arc::new(move |level| {
                let _ = tx.send(level);
            }),
        );
        let send = |app: &str, delta| {
            commands.send(audio::Cmd::App("test".into(), vec![app.to_string()], delta)).unwrap();
            rx.recv_timeout(Duration::from_secs(5)).unwrap().1
        };
        assert_eq!(send("no-session", Some(10)), None);
        let checked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            assert_eq!(send(&exe, Some(-100)), Some((0, true)));
            assert!(volume.GetMute().unwrap().as_bool());
            assert_eq!(send(&exe, Some(10)), Some((10, false)));
            assert!((volume.GetMasterVolume().unwrap() - 0.1).abs() < 0.001);
            assert_eq!(send(&exe, None), Some((10, true)));
            assert!(volume.GetMute().unwrap().as_bool());
            assert_eq!(send(&exe, None), Some((10, false)));
            assert!(!volume.GetMute().unwrap().as_bool());
        }));
        volume.SetMasterVolume(original.0, std::ptr::null())?;
        volume.SetMute(original.1.as_bool(), std::ptr::null())?;
        checked.unwrap();
        println!("OK: idle session, volume, mute, unmute, no session");
    }
    Ok(())
}
