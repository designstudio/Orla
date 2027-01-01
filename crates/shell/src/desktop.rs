use smooth_platform::util::reg_bytes;
use windows::Win32::System::Registry::HKEY_CURRENT_USER;

pub fn current() -> (usize, usize) {
    let key = r"Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops";
    let get = |name| reg_bytes(HKEY_CURRENT_USER, key, name).unwrap_or_default();
    position(&get("VirtualDesktopIDs"), &get("CurrentVirtualDesktop"))
}

fn position(ids: &[u8], active: &[u8]) -> (usize, usize) {
    let all = ids.chunks_exact(16);
    let count = all.len().max(1);
    (all.into_iter().position(|id| id == active).unwrap_or(0) + 1, count)
}

#[test]
fn desktop_order_comes_from_explorer() {
    assert_eq!(position(&[], &[]), (1, 1));
    assert_eq!(position(&[[1; 16], [2; 16]].concat(), &[2; 16]), (2, 2));
}
