#![allow(non_snake_case, dead_code)]
use std::{
    os::windows::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
    ptr::null_mut,
};
pub type H = isize;
pub fn z(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
#[repr(C)]
#[derive(Default, Copy, Clone)]
pub struct Pt {
    pub x: i32,
    pub y: i32,
}
#[repr(C)]
#[derive(Default, Copy, Clone)]
pub struct Rect {
    pub l: i32,
    pub t: i32,
    pub r: i32,
    pub b: i32,
}
#[repr(C)]
#[derive(Default)]
pub struct Msg {
    pub hwnd: H,
    pub msg: u32,
    pub w: usize,
    pub l: H,
    pub time: u32,
    pub pt: Pt,
    pub private: u32,
}
#[repr(C)]
pub struct Class {
    pub style: u32,
    pub proc: extern "system" fn(H, u32, usize, H) -> H,
    pub ce: i32,
    pub we: i32,
    pub inst: H,
    pub icon: H,
    pub cursor: H,
    pub bg: H,
    pub menu: H,
    pub name: *const u16,
}
#[repr(C)]
pub struct Paint {
    pub dc: H,
    pub erase: i32,
    pub rect: Rect,
    pub restore: i32,
    pub update: i32,
    pub rest: [u8; 32],
}
#[repr(C)]
#[derive(Default)]
pub struct MinMax {
    pub res: Pt,
    pub max: Pt,
    pub origin: Pt,
    pub min: Pt,
    pub lim: Pt,
}
#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(s: H) -> H;
    pub fn GetLocalTime(t: *mut u16);
    pub fn CreateMutexW(sa: H, owner: i32, n: *const u16) -> H;
    pub fn GetLastError() -> u32;
}
#[link(name = "user32")]
extern "system" {
    pub fn RegisterClassW(c: *const Class) -> u16;
    pub fn CreateWindowExW(
        e: u32,
        c: *const u16,
        t: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        par: H,
        menu: H,
        inst: H,
        data: H,
    ) -> H;
    pub fn DefWindowProcW(h: H, m: u32, w: usize, l: H) -> H;
    pub fn PostQuitMessage(n: i32);
    pub fn GetMessageW(msg: *mut Msg, h: H, a: u32, b: u32) -> i32;
    pub fn TranslateMessage(m: *const Msg) -> i32;
    pub fn DispatchMessageW(m: *const Msg) -> H;
    pub fn SendMessageW(h: H, m: u32, w: usize, l: H) -> H;
    pub fn PostMessageW(h: H, m: u32, w: usize, l: H) -> i32;
    pub fn SetWindowTextW(h: H, s: *const u16) -> i32;
    pub fn GetWindowTextW(h: H, s: *mut u16, n: i32) -> i32;
    pub fn ShowWindow(h: H, cmd: i32) -> i32;
    pub fn MoveWindow(h: H, x: i32, y: i32, w: i32, ht: i32, repaint: i32) -> i32;
    pub fn SetFocus(h: H) -> H;
    pub fn GetFocus() -> H;
    pub fn GetKeyState(k: i32) -> i16;
    pub fn GetClientRect(h: H, r: *mut Rect) -> i32;
    pub fn LoadIconW(i: H, n: H) -> H;
    pub fn LoadImageW(inst: H, name: H, typ: u32, w: i32, h: i32, flags: u32) -> H;
    pub fn DrawIconEx(
        dc: H,
        x: i32,
        y: i32,
        icon: H,
        w: i32,
        h: i32,
        step: u32,
        brush: H,
        flags: u32,
    ) -> i32;
    pub fn DestroyIcon(h: H) -> i32;
    pub fn LoadCursorW(i: H, n: H) -> H;
    pub fn SetCursor(h: H) -> H;
    pub fn BeginPaint(h: H, p: *mut Paint) -> H;
    pub fn EndPaint(h: H, p: *mut Paint) -> i32;
    pub fn InvalidateRect(h: H, r: H, b: i32) -> i32;
    pub fn DrawTextW(dc: H, s: *const u16, n: i32, r: *mut Rect, f: u32) -> i32;
    pub fn MessageBoxW(h: H, s: *const u16, t: *const u16, m: u32) -> i32;
    pub fn SetProcessDPIAware() -> i32;
    pub fn GetDpiForSystem() -> u32;
    pub fn GetSystemMetrics(i: i32) -> i32;
    pub fn GetDC(h: H) -> H;
    pub fn ReleaseDC(h: H, d: H) -> i32;
    pub fn CreatePopupMenu() -> H;
    pub fn AppendMenuW(h: H, f: u32, id: usize, s: *const u16) -> i32;
    pub fn DestroyMenu(h: H) -> i32;
    pub fn TrackPopupMenu(h: H, f: u32, x: i32, y: i32, r: i32, owner: H, rect: H) -> i32;
    pub fn ClientToScreen(h: H, pt: *mut Pt) -> i32;
    pub fn SetTimer(h: H, id: usize, t: u32, cb: H) -> usize;
}
#[link(name = "gdi32")]
extern "system" {
    pub fn CreateCompatibleDC(dc: H) -> H;
    pub fn DeleteDC(dc: H) -> i32;
    pub fn CreateCompatibleBitmap(dc: H, w: i32, h: i32) -> H;
    pub fn BitBlt(d: H, x: i32, y: i32, w: i32, h: i32, s: H, xx: i32, yy: i32, rop: u32) -> i32;
    pub fn CreateFontW(
        ht: i32,
        w: i32,
        esc: i32,
        ori: i32,
        wt: i32,
        it: u32,
        un: u32,
        st: u32,
        ch: u32,
        o: u32,
        c: u32,
        q: u32,
        p: u32,
        name: *const u16,
    ) -> H;
    pub fn SelectObject(d: H, o: H) -> H;
    pub fn DeleteObject(o: H) -> i32;
    pub fn SetBkMode(d: H, m: i32) -> i32;
    pub fn SetTextColor(d: H, c: u32) -> u32;
    pub fn GetStockObject(i: i32) -> H;
    pub fn GetDIBits(
        d: H,
        b: H,
        start: u32,
        lines: u32,
        bits: *mut u8,
        info: *mut u32,
        mode: u32,
    ) -> i32;
}
#[link(name = "gdiplus")]
extern "system" {
    pub fn GdiplusStartup(token: *mut usize, input: *const usize, output: H) -> i32;
    fn GdipCreateFromHDC(dc: H, g: *mut H) -> i32;
    fn GdipDeleteGraphics(g: H) -> i32;
    fn GdipSetSmoothingMode(g: H, m: i32) -> i32;
    fn GdipCreateSolidFill(c: u32, b: *mut H) -> i32;
    fn GdipDeleteBrush(b: H) -> i32;
    fn GdipFillRectangle(g: H, b: H, x: f32, y: f32, w: f32, h: f32) -> i32;
    fn GdipCreatePath(mode: i32, p: *mut H) -> i32;
    fn GdipAddPathArc(p: H, x: f32, y: f32, w: f32, h: f32, start: f32, angle: f32) -> i32;
    fn GdipClosePathFigure(p: H) -> i32;
    fn GdipFillPath(g: H, b: H, p: H) -> i32;
    fn GdipDeletePath(p: H) -> i32;
    fn GdipCreatePen1(c: u32, w: f32, u: i32, p: *mut H) -> i32;
    fn GdipDeletePen(p: H) -> i32;
    fn GdipDrawArc(g: H, p: H, x: f32, y: f32, w: f32, h: f32, start: f32, angle: f32) -> i32;
    fn GdipDrawLine(g: H, p: H, x: f32, y: f32, x2: f32, y2: f32) -> i32;
}
pub fn font(size: i32, bold: bool, icon: bool) -> H {
    unsafe {
        CreateFontW(
            -size,
            0,
            0,
            0,
            if bold { 600 } else { 400 },
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            z(if icon {
                "Segoe MDL2 Assets"
            } else {
                "Segoe UI"
            })
            .as_ptr(),
        )
    }
}
pub struct Canvas {
    pub dc: H,
    pub bmp: H,
    old: H,
    g: H,
    pub s: f32,
    pub w: i32,
    pub h: i32,
    pub ww: i32,
    pub hh: i32,
    fonts: std::collections::HashMap<(i32, bool, bool), H>,
}
impl Canvas {
    pub fn new(dc: H, w: i32, h: i32, s: f32) -> Self {
        unsafe {
            let d = CreateCompatibleDC(dc);
            let bmp = CreateCompatibleBitmap(dc, w, h);
            let old = SelectObject(d, bmp);
            let mut g = 0;
            GdipCreateFromHDC(d, &mut g);
            GdipSetSmoothingMode(g, 4);
            SetBkMode(d, 1);
            Self {
                dc: d,
                bmp,
                old,
                g,
                s,
                w: (w as f32 / s) as i32,
                h: (h as f32 / s) as i32,
                ww: w,
                hh: h,
                fonts: Default::default(),
            }
        }
    }
    pub fn px(&self, n: i32) -> i32 {
        (n as f32 * self.s).round() as i32
    }
    pub fn rect(&self, x: i32, y: i32, w: i32, h: i32, r: i32, c: u32) {
        if w <= 0 || h <= 0 {
            return;
        }
        unsafe {
            let s = self.s;
            let (x, y, w, h, r) = (
                x as f32 * s,
                y as f32 * s,
                w as f32 * s,
                h as f32 * s,
                r.min(w / 2).min(h / 2) as f32 * s,
            );
            let mut b = 0;
            GdipCreateSolidFill(0xff000000 | c, &mut b);
            if r < 0.5 {
                GdipFillRectangle(self.g, b, x, y, w, h);
            } else {
                let mut p = 0;
                GdipCreatePath(0, &mut p);
                let d = 2. * r;
                for (xx, yy, a) in [
                    (x, y, 180.),
                    (x + w - d, y, 270.),
                    (x + w - d, y + h - d, 0.),
                    (x, y + h - d, 90.),
                ] {
                    GdipAddPathArc(p, xx, yy, d, d, a, 90.);
                }
                GdipClosePathFigure(p);
                GdipFillPath(self.g, b, p);
                GdipDeletePath(p);
            }
            GdipDeleteBrush(b);
        }
    }
    pub fn arc(&self, x: i32, y: i32, r: i32, width: i32, start: f32, len: f32, c: u32) {
        unsafe {
            let mut p = 0;
            let s = self.s;
            GdipCreatePen1(c | 0xff000000, width as f32 * s, 2, &mut p);
            GdipDrawArc(
                self.g,
                p,
                (x - r) as f32 * s,
                (y - r) as f32 * s,
                (2 * r) as f32 * s,
                (2 * r) as f32 * s,
                start,
                len,
            );
            GdipDeletePen(p);
        }
    }
    pub fn text(
        &mut self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        size: i32,
        c: u32,
        bold: bool,
        align: u32,
        t: &str,
    ) {
        if w <= 0 {
            return;
        }
        unsafe {
            let key = (self.px(size), bold, align >= 4);
            let f = *self
                .fonts
                .entry(key)
                .or_insert_with(|| font(key.0, bold, key.2));
            let orig = SelectObject(self.dc, f);
            SetTextColor(self.dc, c.swap_bytes() >> 8);
            let mut r = Rect {
                l: self.px(x),
                t: self.px(y),
                r: self.px(x + w),
                b: self.px(y + h),
            };
            DrawTextW(self.dc, z(t).as_ptr(), -1, &mut r, 0x8824 | (align & 3));
            SelectObject(self.dc, orig);
        }
    }
    pub fn app_icon(&self, x: i32, y: i32, size: i32) {
        let s = self.px(size);
        unsafe {
            let handle = LoadImageW(GetModuleHandleW(0), 1, 1, s, s, 0);
            if handle != 0 {
                DrawIconEx(self.dc, self.px(x), self.px(y), handle, s, s, 0, 0, 3);
                DestroyIcon(handle);
            }
        }
    }
    pub fn icon(&mut self, x: i32, y: i32, size: i32, c: u32, t: &str) {
        self.text(
            x - size / 2 - 3,
            y - size / 2 - 4,
            size + 6,
            size + 8,
            size,
            c,
            false,
            5,
            t,
        )
    }
}
impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            GdipDeleteGraphics(self.g);
            SelectObject(self.dc, self.old);
            DeleteObject(self.bmp);
            DeleteDC(self.dc);
            for f in self.fonts.values() {
                DeleteObject(*f);
            }
        }
    }
}
#[repr(C)]
struct Dialog {
    size: u32,
    owner: H,
    inst: H,
    filter: *const u16,
    custom: H,
    max: u32,
    index: u32,
    file: *mut u16,
    cap: u32,
    ft: H,
    ftc: u32,
    dir: *const u16,
    title: *const u16,
    flags: u32,
    off: u16,
    ext: u16,
    default_ext: *const u16,
    data: H,
    hook: H,
    tm: H,
    res: H,
    res1: u32,
    ex: u32,
}
#[link(name = "comdlg32")]
extern "system" {
    fn GetSaveFileNameW(d: *mut Dialog) -> i32;
    fn GetOpenFileNameW(d: *mut Dialog) -> i32;
    fn CommDlgExtendedError() -> u32;
}
#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(h: H, op: *const u16, path: *const u16, p: H, d: H, show: i32) -> H;
}
pub fn open(h: H, p: &Path) -> Result<(), String> {
    let name: Vec<_> = p.as_os_str().encode_wide().chain([0]).collect();
    if unsafe { ShellExecuteW(h, z("open").as_ptr(), name.as_ptr(), 0, 0, 1) } <= 32 {
        Err(format!(
            "Öffnen nicht möglich. Datei oder Ordner:\n{}",
            p.display()
        ))
    } else {
        Ok(())
    }
}
pub fn dialog(
    owner: H,
    save: bool,
    ext: &str,
    name: &str,
    dir: Option<&Path>,
) -> Result<Option<PathBuf>, String> {
    unsafe {
        let mut d: Dialog = std::mem::zeroed();
        let mut file = vec![0u16; 32768];
        let n = z(name);
        file[..n.len()].copy_from_slice(&n);
        let filter = z(&format!("{} (*.{ext})\0*.{ext}\0", ext.to_uppercase()));
        let e = z(ext);
        let path = dir.map(|p| p.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>());
        let title = z(if save {
            "Unter neuem Dateinamen speichern"
        } else {
            "Sicherung auswählen"
        });
        d.size = std::mem::size_of::<Dialog>() as u32;
        d.owner = owner;
        d.file = file.as_mut_ptr();
        d.cap = file.len() as u32;
        d.filter = filter.as_ptr();
        d.index = 1;
        d.title = title.as_ptr();
        d.default_ext = e.as_ptr();
        d.dir = path.as_ref().map_or(null_mut(), |p| p.as_ptr());
        d.flags = 0x8080c | if save { 0 } else { 0x1000 };
        if (if save {
            GetSaveFileNameW(&mut d)
        } else {
            GetOpenFileNameW(&mut d)
        }) == 0
        {
            let code = CommDlgExtendedError();
            return if code == 0 {
                Ok(None)
            } else {
                Err(format!("Dateidialog nicht verfügbar ({code})."))
            };
        }
        let p = PathBuf::from(std::ffi::OsString::from_wide(
            &file[..file.iter().position(|v| *v == 0).unwrap_or(0)],
        ));
        if !p.extension().is_some_and(|s| s.eq_ignore_ascii_case(ext)) {
            return Err(format!("Bitte eine Datei mit der Endung .{ext} wählen."));
        }
        Ok(Some(p))
    }
}
