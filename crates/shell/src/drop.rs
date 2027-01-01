//! Files and text dragged onto the bar from other programs.
use crate::win::{push, Ev};
use smooth_platform::clipboard;
use smooth_platform::util::hwnd;
use std::cell::{Cell, RefCell};
use std::sync::atomic::Ordering::Relaxed;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Ole::*;
use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::System::DataExchange::RegisterClipboardFormatW;
use windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS;
use windows::Win32::UI::Shell::*;

type Route = (isize, [i32; 4], String);
thread_local! { static APP: RefCell<Option<Route>> = const { RefCell::new(None) }; }
pub fn route(to: Option<Route>) { APP.with(|r| r.replace(to)); }

// Let the application's Shell handler decide whether it accepts the file list.
// Only offer COPY, never move or delete the source.
fn deliver(path: &str, data: &IDataObject, pt: &POINTL) -> Result<DROPEFFECT> {
    let path = std::path::Path::new(path);
    if !path.is_absolute() || !path.extension().is_some_and(|s| s.eq_ignore_ascii_case("exe")) {
        return Ok(DROPEFFECT_NONE);
    }
    unsafe {
        let item: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(path.as_os_str()), None)?;
        let target: IDropTarget = item.BindToHandler(None, &BHID_SFUIObject)?;
        let mut effect = DROPEFFECT_COPY;
        target.DragEnter(data, MODIFIERKEYS_FLAGS(1), *pt, &mut effect)?;
        if effect != DROPEFFECT_COPY {
            target.DragLeave()?;
            return Ok(DROPEFFECT_NONE);
        }
        target.Drop(data, MODIFIERKEYS_FLAGS(0), *pt, &mut effect)?;
        Ok(effect)
    }
}

#[implement(IDropTarget)]
struct Target {
    win: isize,
    /// Whether there is anything we can keep in what is being dragged.
    good: Cell<bool>,
    /// Draws the dragged picture under the pointer, as Explorer does.
    helper: Option<IDropTargetHelper>,
    source: RefCell<Option<IDataObject>>,
    picture: Cell<isize>,
}

fn format(cf: CLIPBOARD_FORMAT) -> FORMATETC {
    FORMATETC { cfFormat: cf.0, ptd: std::ptr::null_mut(), dwAspect: DVASPECT_CONTENT.0, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32 }
}
fn files(d: &IDataObject) -> Vec<String> {
    unsafe {
        let Ok(mut m) = d.GetData(&format(CF_HDROP)) else { return vec![] };
        let v = if m.tymed == TYMED_HGLOBAL.0 as u32 { clipboard::dropped(HDROP(m.u.hGlobal.0)) } else { vec![] };
        ReleaseStgMedium(&mut m);
        v
    }
}
fn text(d: &IDataObject) -> Option<String> {
    unsafe {
        let mut m = d.GetData(&format(CF_UNICODETEXT)).ok()?;
        let s = if m.tymed == TYMED_HGLOBAL.0 as u32 { clipboard::text_in(m.u.hGlobal) } else { None };
        ReleaseStgMedium(&mut m);
        s
    }
}

/// The Shell publishes its drag-image HWND as a 32-bit value even on x64.
fn drag_window(source: &IDataObject) -> Option<isize> {
    use windows::Win32::UI::WindowsAndMessaging::IsWindow;
    unsafe {
        let kind = RegisterClipboardFormatW(w!("DragWindow"));
        if kind == 0 { return None; }
        let mut medium = source.GetData(&format(CLIPBOARD_FORMAT(kind as u16))).ok()?;
        let image = (|| {
            if medium.tymed != TYMED_HGLOBAL.0 as u32 { return None; }
            let mem = medium.u.hGlobal;
            if GlobalSize(mem) < size_of::<u32>() { return None; }
            let data = GlobalLock(mem).cast::<u32>();
            if data.is_null() { return None; }
            let handle = data.read_unaligned() as isize;
            let _ = GlobalUnlock(mem);
            (IsWindow(Some(hwnd(handle))).as_bool() && smooth_platform::wins::class_of(handle) == "SysDragImage").then_some(handle)
        })();
        ReleaseStgMedium(&mut medium);
        image
    }
}

impl Target {
    fn raise_picture(&self) {
        let mut image = self.picture.get();
        if image == 0 {
            image = self.source.borrow().as_ref().and_then(drag_window).unwrap_or(0);
            self.picture.set(image);
        }
        if image != 0 { crate::win::raise(image); }
    }

    fn clear_picture(&self) {
        self.picture.set(0);
        self.source.replace(None);
    }
    fn effect(&self) -> DROPEFFECT {
        if self.good.get() {
            DROPEFFECT_COPY
        } else {
            DROPEFFECT_NONE
        }
    }
}
impl IDropTarget_Impl for Target_Impl {
    fn DragEnter(&self, d: Ref<IDataObject>, _: MODIFIERKEYS_FLAGS, pt: &POINTL, out: *mut DROPEFFECT) -> Result<()> {
        unsafe {
            let ok = !crate::take::OURS.load(Relaxed) && d.as_ref().is_some_and(|d| [CF_HDROP, CF_UNICODETEXT].iter().any(|f| d.QueryGetData(&format(*f)).is_ok()));
            route(None);
            self.good.set(ok);
            self.clear_picture();
            if ok { self.source.replace(d.as_ref().cloned()); }
            *out = self.effect();
            if let (Some(h), Some(d)) = (&self.helper, d.as_ref()) {
                let _ = h.DragEnter(hwnd(self.win), d, &POINT { x: pt.x, y: pt.y }, self.effect());
            }
        }
        if self.good.get() {
            self.raise_picture();
            push(Ev::Drag(self.win, Some((pt.x, pt.y))));
        }
        Ok(())
    }
    fn DragOver(&self, _: MODIFIERKEYS_FLAGS, pt: &POINTL, out: *mut DROPEFFECT) -> Result<()> {
        unsafe {
            *out = self.effect();
            if let Some(h) = &self.helper {
                let _ = h.DragOver(&POINT { x: pt.x, y: pt.y }, self.effect());
            }
        }
        if self.good.get() {
            self.raise_picture();
            push(Ev::Drag(self.win, Some((pt.x, pt.y))));
        }
        Ok(())
    }
    fn DragLeave(&self) -> Result<()> {
        self.clear_picture();
        if let Some(h) = &self.helper {
            unsafe {
                let _ = h.DragLeave();
            }
        }
        if self.good.get() {
            push(Ev::Drag(self.win, None));
        }
        Ok(())
    }
    fn Drop(&self, d: Ref<IDataObject>, _: MODIFIERKEYS_FLAGS, pt: &POINTL, out: *mut DROPEFFECT) -> Result<()> {
        self.clear_picture();
        let app = APP.with(|r| r.take());
        if let Some((win, [l,t,r,b], path)) = app {
            let mut effect = DROPEFFECT_NONE;
            if let Some(data) = d.as_ref() {
                if win == self.win && self.good.get() && (l..r).contains(&pt.x) && (t..b).contains(&pt.y)
                    && unsafe { (*out).0 & DROPEFFECT_COPY.0 != 0 && data.QueryGetData(&format(CF_HDROP)).is_ok() } {
                    effect = deliver(&path, data, pt).unwrap_or(DROPEFFECT_NONE);
                }
                if let Some(h) = &self.helper {
                    unsafe { let _ = h.Drop(data, &POINT { x: pt.x, y: pt.y }, effect); }
                }
            }
            unsafe { *out = effect; }
            push(Ev::Drag(self.win, None));
            return Ok(());
        }
        unsafe { *out = self.effect() };
        if let Some(d) = d.as_ref().filter(|_| self.good.get()) {
            if let Some(h) = &self.helper {
                unsafe {
                    let _ = h.Drop(d, &POINT { x: pt.x, y: pt.y }, self.effect());
                }
            }
            let f = files(d);
            let t = if f.is_empty() { text(d) } else { None };
            push(Ev::Drop(self.win, f, t));
        }
        Ok(())
    }
}

/// Let things be dropped on a window.
pub fn accept(win: isize) {
    unsafe {
        let helper = CoCreateInstance(&CLSID_DragDropHelper, None, CLSCTX_INPROC_SERVER).ok();
        let t: IDropTarget = Target { win, good: Cell::new(false), helper, source: RefCell::new(None), picture: Cell::new(0) }.into();
        let _ = RegisterDragDrop(hwnd(win), &t);
    }
}
pub fn refuse(win: isize) {
    unsafe {
        let _ = RevokeDragDrop(hwnd(win));
    }
}
