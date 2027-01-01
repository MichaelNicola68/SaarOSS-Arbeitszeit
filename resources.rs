//! Windows-COFF-Ressourcen für Rust/MinGW ohne externen Ressourcencompiler
use std::fs;
fn w(v: &mut Vec<u8>, n: usize) {
    v.extend((n as u16).to_le_bytes())
}
fn d(v: &mut Vec<u8>, n: usize) {
    v.extend((n as u32).to_le_bytes())
}
fn pad(v: &mut Vec<u8>) {
    while v.len() % 4 != 0 {
        v.push(0)
    }
}
#[repr(C)]
#[derive(Default)]
struct Pixels {
    width: u32,
    height: u32,
    stride: i32,
    format: i32,
    first: *const u8,
    reserved: usize,
}
#[link(name = "gdiplus")]
extern "system" {
    fn GdiplusStartup(token: *mut usize, input: *const usize, output: isize) -> i32;
    fn GdipCreateBitmapFromFile(file: *const u16, out: *mut isize) -> i32;
    fn GdipBitmapLockBits(
        bitmap: isize,
        rect: *const i32,
        flags: u32,
        format: i32,
        pixels: *mut Pixels,
    ) -> i32;
    fn GdipBitmapUnlockBits(bitmap: isize, pixels: *mut Pixels) -> i32;
    fn GdipDisposeImage(bitmap: isize) -> i32;
}
fn artwork() -> (usize, Vec<u8>) {
    unsafe {
        let mut token = 0;
        let mut image = 0;
        let mut p = Pixels::default();
        let name = "Arbeitszeit.png\0".encode_utf16().collect::<Vec<_>>();
        assert_eq!(GdiplusStartup(&mut token, [1usize, 0, 0, 0].as_ptr(), 0), 0);
        assert_eq!(GdipCreateBitmapFromFile(name.as_ptr(), &mut image), 0);
        assert_eq!(
            GdipBitmapLockBits(image, std::ptr::null(), 1, 0x26200A, &mut p),
            0
        );
        assert_eq!(p.width, p.height);
        let w = p.width as usize;
        assert!(w >= 256 && w <= 8192);
        let mut bytes = Vec::with_capacity(w * w * 4);
        for i in 0..w {
            let ptr = p.first.offset(i as isize * p.stride as isize);
            bytes.extend_from_slice(std::slice::from_raw_parts(ptr, 4 * w));
        }
        GdipBitmapUnlockBits(image, &mut p);
        GdipDisposeImage(image);
        (w, bytes)
    }
}
// Area sampling with alpha weighting avoids dark fringes around small Windows icons.
fn icon(n: usize, side: usize, image: &[u8]) -> Vec<u8> {
    let mut v = vec![];
    for k in [40, n, 2 * n, 0x200001, 0, 4 * n * n, 0, 0, 0, 0] {
        d(&mut v, k)
    }
    let stride = 4 * n.div_ceil(32);
    let mut mask = vec![0u8; stride * n];
    for y in (0..n).rev() {
        for x in 0..n {
            let mut sum = [0u64; 4];
            let (l, r, t, b) = (x * side, (x + 1) * side, y * side, (y + 1) * side);
            for j in t / n..b.div_ceil(n) {
                let h = b.min((j + 1) * n) - t.max(j * n);
                for i in l / n..r.div_ceil(n) {
                    let w = r.min((i + 1) * n) - l.max(i * n);
                    let pos = 4 * (j * side + i);
                    let weight = (w * h) as u64 * image[pos + 3] as u64;
                    for ch in 0..3 {
                        sum[ch] += weight * image[pos + ch] as u64;
                    }
                    sum[3] += weight;
                }
            }
            let area = (side * side) as u64;
            let a = (sum[3] + area / 2) / area;
            if a == 0 {
                mask[(n - 1 - y) * stride + x / 8] |= 128 >> (x % 8);
                d(&mut v, 0);
            } else {
                for ch in 0..3 {
                    v.push(((sum[ch] + sum[3] / 2) / sum[3]) as u8);
                }
                v.push(a as u8);
            }
        }
    }
    v.extend(mask);
    v
}
fn wide(s: &str) -> Vec<u8> {
    s.encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect()
}
fn block(key: &str, typ: usize, val: Vec<u8>, children: Vec<Vec<u8>>) -> Vec<u8> {
    let mut v = vec![];
    w(&mut v, 0);
    w(&mut v, val.len() / (1 + typ));
    w(&mut v, typ);
    v.extend(wide(key));
    pad(&mut v);
    v.extend(val);
    for item in children {
        pad(&mut v);
        v.extend(item)
    }
    let len = (v.len() as u16).to_le_bytes();
    v[..2].copy_from_slice(&len);
    v
}
fn version() -> Vec<u8> {
    let mut header = vec![];
    for n in [
        0xFEEF04BD, 0x10000, 0x10001, 0x10000, 0x10001, 0x10000, 63, 0, 0x40004, 1, 0, 0, 0,
    ] {
        d(&mut header, n)
    }
    let items = [
        ("CompanyName", "SaarOSS.de - Michael Nicola"),
        ("FileDescription", "SaarOSS Arbeitszeit"),
        ("FileVersion", "1.1.1.0"),
        ("ProductName", "SaarOSS Arbeitszeit"),
        ("ProductVersion", "1.1.1.0"),
        ("OriginalFilename", "SaarOSS-Arbeitszeit.exe"),
        (
            "Comments",
            "Programmiert von: ChatGPT (OpenAI) · Lizenz: GPL-3.0 Open Source",
        ),
    ];
    let strings = block(
        "040704B0",
        1,
        vec![],
        items
            .iter()
            .map(|(k, s)| block(k, 1, wide(s), vec![]))
            .collect(),
    );
    block(
        "VS_VERSION_INFO",
        0,
        header,
        vec![
            block("StringFileInfo", 1, vec![], vec![strings]),
            block(
                "VarFileInfo",
                1,
                vec![],
                vec![block("Translation", 0, vec![7, 4, 176, 4], vec![])],
            ),
        ],
    )
}
fn main() {
    let (side, pixels) = artwork();
    let sizes = [
        16, 20, 24, 28, 32, 36, 40, 44, 48, 56, 60, 64, 72, 80, 96, 128, 256,
    ];
    let n = sizes.len();
    let mut ico = vec![0, 0, 1, 0, n as u8, 0];
    let mut group = ico.clone();
    let mut images = vec![];
    let mut files = vec![];
    for (i, k) in sizes.into_iter().enumerate() {
        let data = icon(k, side, &pixels);
        for v in [&mut ico, &mut group] {
            v.extend([k as u8, k as u8, 0, 0, 1, 0, 32, 0]);
            d(v, data.len())
        }
        d(&mut ico, 6 + n * 16 + images.len());
        w(&mut group, i + 1);
        images.extend_from_slice(&data);
        files.push(data);
    }
    ico.extend(images);
    fs::write("zeit.ico", ico).unwrap();
    let manifest = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
<assemblyIdentity name="SaarOSS.Arbeitszeit" processorArchitecture="amd64" type="win32" version="1.1.1.0"/>
<dependency><dependentAssembly><assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/></dependentAssembly></dependency>
<trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges><requestedExecutionLevel level="asInvoker" uiAccess="false"/></requestedPrivileges></security></trustInfo>
<application xmlns="urn:schemas-microsoft-com:asm.v3"><windowsSettings><dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true</dpiAware></windowsSettings></application>
</assembly>"#;
    let types = [
        (3, files),
        (14, vec![group]),
        (16, vec![version()]),
        (24, vec![manifest.as_bytes().to_vec()]),
    ];
    let mut data = vec![0; 16 + 8 * types.len()];
    data[14] = types.len() as u8;
    let mut rel = vec![];
    fn set(v: &mut [u8], i: usize, n: usize) {
        v[i..i + 4].copy_from_slice(&(n as u32).to_le_bytes())
    }
    for (t, (kind, entries)) in types.into_iter().enumerate() {
        let start = data.len();
        set(&mut data, 16 + t * 8, kind);
        set(&mut data, 20 + t * 8, start | 0x80000000);
        data.resize(start + 16 + 8 * entries.len(), 0);
        data[start + 14] = entries.len() as u8;
        for (i, buf) in entries.into_iter().enumerate() {
            let offset = data.len();
            set(&mut data, start + 16 + i * 8, i + 1);
            set(&mut data, start + 20 + i * 8, offset | 0x80000000);
            data.resize(offset + 16, 0);
            data[offset + 14] = 1;
            d(&mut data, 1031);
            d(&mut data, offset + 24);
            d(&mut rel, offset + 24);
            d(&mut rel, 0);
            w(&mut rel, 3);
            d(&mut data, offset + 40);
            d(&mut data, buf.len());
            d(&mut data, 0);
            d(&mut data, 0);
            data.extend(buf);
            pad(&mut data)
        }
    }
    let mut out = vec![];
    w(&mut out, 0x8664);
    w(&mut out, 1);
    d(&mut out, 0);
    d(&mut out, 60 + data.len() + rel.len());
    d(&mut out, 1);
    d(&mut out, 0);
    out.extend(b".rsrc\0\0\0");
    for i in [
        0,
        0,
        data.len(),
        60,
        60 + data.len(),
        0,
        rel.len() / 10,
        0x40300040,
    ] {
        d(&mut out, i)
    }
    out.extend(data);
    out.extend(rel);
    out.extend(b".rsrc\0\0\0");
    d(&mut out, 0);
    w(&mut out, 1);
    w(&mut out, 0);
    out.extend([3, 0]);
    d(&mut out, 4);
    fs::write("zeit.o", out).unwrap();
    let license = fs::read_to_string("COPYING.txt")
        .unwrap()
        .replace('\r', "")
        .replace('\\', "\\\\")
        .replace('{', "\\{")
        .replace('}', "\\}")
        .replace('\n', "\\par\n");
    fs::write("Lizenz.rtf",format!("{{\\rtf1\\ansi\\deff0{{\\fonttbl{{\\f0 Segoe UI;}}}}\\fs18 SaarOSS Arbeitszeit 1.1.1\\par SaarOSS.de - Michael Nicola\\par Programmiert von: ChatGPT (OpenAI)\\par GPL-3.0 Open Source\\par\\par {license}}}")).unwrap()
}
