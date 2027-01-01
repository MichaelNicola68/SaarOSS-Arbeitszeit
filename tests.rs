use super::*;
use std::fs;
fn demo() -> Book {
    let mut b = Book {
        profile: Some(
            [
                "Erika Musterfrau",
                "Musterbetrieb",
                "Musterstraße 7",
                "66111 Saarbrücken",
                "0681 000000",
                "erika@example.org",
            ]
            .map(str::to_string),
        ),
        ..Default::default()
    };
    b.place(None, "Firma Müller", false).unwrap();
    b.place(None, "Werkstatt", false).unwrap();
    b.place(None, "Büro Saarbrücken", false).unwrap();
    for i in 1..=28 {
        let id = if i % 3 == 0 {
            3
        } else if i % 2 == 0 {
            2
        } else {
            1
        };
        b.rows.push(
            Shift::new(
                id,
                &format!("{i}.12.2026"),
                "08:00",
                if id == 1 { "16:30" } else { "14:15" },
                "30",
                ["", "Kundentermin", "Montage", "Dokumentation"][id as usize],
            )
            .unwrap()
            .with_km(["", "24,8", "12,50", "0"][id as usize])
            .unwrap(),
        );
    }
    b.check().unwrap();
    b
}
fn scratch() -> Store {
    Store(std::env::temp_dir().join(format!(
            "SaarOSS-QA-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        )))
}
#[test]
fn kalender() {
    assert_eq!(Date(2026, 12, 31).weekday(), 3);
    assert!(Date::parse("29.2.2024").is_ok());
    for d in [
        "29.2.2100",
        "31.4.2025",
        "01.13.2024",
        "0.1.2025",
        "1.1.20000",
    ] {
        assert!(Date::parse(d).is_err())
    }
    assert_eq!(Date(2027, 1, 1).month(-1), Date(2026, 12, 1))
}
#[test]
fn uhrzeit() {
    for (s, t) in [("8", 480), ("08:15", 495), ("815", 495), ("2359", 1439)] {
        assert_eq!(time(s), Ok(t))
    }
    for s in ["24:00", "16:80", "8:5", "-10", "ä", ""] {
        assert!(time(s).is_err())
    }
}
#[test]
fn pausen() {
    for p in ["-3", "60", "61", "4.1"] {
        assert!(Shift::new(1, "1.1.2026", "8", "9", p, "").is_err())
    }
    assert_eq!(demo().rows.last().unwrap().net(), 480);
    assert!(Shift::new(1, "1.1.2026", "8", "8", "0", "").is_err())
}
#[test]
fn nachtschicht() {
    let mut b = demo();
    let n = Shift::new(1, "30.11.2026", "22", "6", "30", "").unwrap();
    assert_eq!(n.net(), 450);
    b.rows.push(n);
    assert!(b.check().is_ok());
    assert_eq!(
        b.select(Date(2026, 11, 1), Date(2026, 11, 30), None).len(),
        1
    );
    b.rows
        .push(Shift::new(2, "1.12.2026", "05:59", "8", "", "").unwrap());
    assert!(b.check().is_err())
}
#[test]
fn grenzen() {
    let mut b = demo();
    b.rows
        .push(Shift::new(2, "01.12.2026", "16:30", "18", "", "").unwrap());
    assert!(b.check().is_ok());
    b.rows.push(b.rows[0].clone());
    assert!(b.check().is_err())
}
#[test]
fn arbeitsplaetze() {
    let mut b = demo();
    assert_eq!(b.place(None, "  firma müller ", true), Ok(1));
    assert!(b.place(None, "werkstatt", false).is_err());
    assert!(b.remove(2).is_err());
    assert!(b.place(Some(2), "Garage", false).is_ok());
    assert!(b.place(None, "   ", true).is_err());
}
#[test]
fn auswertung() {
    let b = demo();
    let ids = b.select(Date(2026, 12, 1), Date(2026, 12, 3), None);
    assert_eq!(b.totals(&ids).iter().map(|t| t.1).sum::<i32>(), 1170);
    assert_eq!(
        b.select(Date(2026, 12, 1), Date(2026, 12, 3), Some(2))
            .len(),
        1
    )
}
#[test]
fn csv_schutz() {
    let mut b = demo();
    b.rows[0].note = "=1+1;\"".into();
    let csv = b.csv(&[0]);
    assert!(csv.contains("\"'=1+1;\"\"\""));
    assert!(csv.contains("5,75"))
}
#[test]
fn pruefsumme() {
    let b = demo();
    let txt = b.encode().unwrap();
    assert!(Book::decode(&txt.replace("Montage", "Fehler")).is_err());
    assert_eq!(Book::decode(&txt).unwrap(), b);
    assert!(Book::decode("unbekannt").is_err());
}
#[test]
fn wiederherstellung() {
    let s = scratch();
    let b = demo();
    s.save(&b, &Book::default(), false).unwrap();
    let mut b2 = b.clone();
    b2.rows.remove(0);
    s.save(&b2, &b, false).unwrap();
    let old = read(
        &fs::read_dir(s.backups())
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path(),
    )
    .unwrap();
    assert_eq!(old, b);
    s.save(&old, &b2, false).unwrap();
    assert_eq!(s.load().unwrap(), b);
    assert!(s.save(&b, &b2, false).is_err());
    fs::write(s.file(), "kaputt").unwrap();
    assert!(s.load().is_err());
    s.save(&b, &Book::default(), true).unwrap();
    assert_eq!(s.load().unwrap(), b)
}
#[test]
fn rotation() {
    let s = scratch();
    let b = demo();
    s.save(&b, &Book::default(), false).unwrap();
    for _ in 0..32 {
        s.save(&b, &b, false).unwrap()
    }
    assert_eq!(fs::read_dir(s.backups()).unwrap().count(), 30)
}
#[test]
fn pdf_export() {
    let mut b = demo();
    for name in ["Muster", "Lang"] {
        let ids = (0..b.rows.len()).collect::<Vec<_>>();
        let txt = pdf::report(&b, &ids, Date(2026, 12, 1), Date(2026, 12, 31), today()).unwrap();
        assert!(txt.contains("/Count 2") || name == "Lang");
        fs::write(format!("{name}.pdf"), txt).unwrap();
        b.profile = Some(std::array::from_fn(|_| "W".repeat(80)));
        b.places.insert(1, "W".repeat(80));
        for r in &mut b.rows {
            r.note = "W".repeat(240);
        }
    }
}
#[test]
fn oberflaeche() {
    start_gdi();
    unsafe {
        let h = window();
        assert_ne!(h, 0);
        let s = scratch();
        let mut a = App::new(h, Book::default(), s);
        assert!(!a.ed.contains(&0));
        assert!(a.welcome);
        put(a.ed[9], "Erika Musterfrau");
        a.act(Act::Profile).unwrap();
        assert_eq!(a.tab, 0);
        for (i, t) in ["Werk 1", "1.2.2026", "8", "16:30", "30", "Test"]
            .iter()
            .enumerate()
        {
            put(a.ed[i], t)
        }
        a.act(Act::Entry).unwrap();
        assert_eq!(a.book.rows[0].net(), 480);
        a.act(Act::Edit(0)).unwrap();
        put(a.ed[3], "17");
        a.act(Act::Entry).unwrap();
        assert_eq!(a.store.load().unwrap().rows[0].net(), 510);
        a.book = demo();
        a.month = Date(2026, 12, 1);
        a.set_range(a.month, a.month.last());
        a.reset();
        put(a.ed[15], "12,50");
        for (w, ht, s) in [
            (1240, 805, 1.),
            (896, 564, 0.8),
            (1680, 1056, 1.5),
            (5120, 1440, 1.0),
        ] {
            for t in 0..6 {
                a.tab = if t == 5 { 3 } else { t };
                a.welcome = t == 5;
                a.status.clear();
                if t == 5 {
                    for e in &a.ed[9..] {
                        put(*e, "")
                    }
                }
                let dc = GetDC(h);
                let mut c = Canvas::new(dc, w, ht, s);
                a.draw(&mut c);
                a.layout(&c);
                for hit in &a.hits {
                    assert!(hit.x + hit.w <= c.w && hit.y + hit.h <= c.h, "{:?}", hit.i)
                }
                for (i, p) in a.pos.iter().enumerate() {
                    if let Some((x, y, w, h)) = *p {
                        c.text(x, y, w, h, 16, INK, false, 0, &a.field(i));
                    }
                }
                if w == 1240 || w == 896 && t <= 2 {
                    let temp = CreateCompatibleBitmap(dc, 1, 1);
                    let orig = SelectObject(c.dc, temp);
                    let mut info = [0u32; 12];
                    info[0] = 40;
                    info[1] = w as u32;
                    info[2] = ht as u32;
                    info[3] = 0x200001;
                    let mut data = vec![0; (w * ht * 4) as usize];
                    GetDIBits(
                        dc,
                        c.bmp,
                        0,
                        ht as u32,
                        data.as_mut_ptr(),
                        info.as_mut_ptr(),
                        0,
                    );
                    SelectObject(c.dc, orig);
                    DeleteObject(temp);
                    let mut out = b"BM".to_vec();
                    for num in [54 + data.len() as u32, 0, 54] {
                        out.extend(num.to_le_bytes())
                    }
                    for n in &info[..10] {
                        out.extend(n.to_le_bytes())
                    }
                    out.extend(data);
                    fs::write(format!("Test-{w}-{t}.bmp"), out).unwrap();
                }
                ReleaseDC(h, dc);
            }
        }
    }
}

#[test]
fn fenster_und_eingabe() {
    #[link(name = "user32")]
    extern "system" {
        fn SetWindowPos(h: H, after: H, x: i32, y: i32, w: i32, ht: i32, flags: u32) -> i32;
        fn UpdateWindow(h: H) -> i32;
        fn IsWindowVisible(h: H) -> i32;
        fn DestroyWindow(h: H) -> i32;
    }
    start_gdi();
    unsafe {
        let h = window();
        assert_ne!(h, 0);
        let s = scratch();
        let a = App::new(h, Book::default(), s);
        APP.with(|cell| *cell.borrow_mut() = Some(a));
        SetWindowPos(h, 0, -29000, -29000, 1270, 860, 0x54);
        InvalidateRect(h, 0, 0);
        UpdateWindow(h);
        let click = |act: Act| {
            let p = access(|a| {
                let hit = a.hits.iter().find(|t| t.i == act).unwrap();
                let x = ((hit.x + hit.w / 2) as f32 * a.s) as H;
                let y = ((hit.y + hit.h / 2) as f32 * a.s) as H;
                x | (y << 16)
            });
            SendMessageW(h, 0x201, 0, p);
            SendMessageW(h, 0x202, 0, p);
            UpdateWindow(h);
        };
        let e = access(|a| a.ed);
        assert_ne!(IsWindowVisible(e[9]), 0);
        put(e[9], "Erika Musterfrau");
        put(e[11], "Teststraße 1");
        put(e[12], "12345 Musterstadt");
        click(Act::Profile);
        assert_ne!(IsWindowVisible(e[0]), 0);
        assert_eq!(IsWindowVisible(e[9]), 0);
        for (i, t) in ["Büro", "01.12.2026", "08:00", "16:00", "45", "Übergabe"]
            .iter()
            .enumerate()
        {
            put(e[i], t)
        }
        assert_ne!(IsWindowVisible(e[15]), 0);
        put(e[15], "13,75");
        click(Act::Calendar(1));
        click(Act::Pick(2));
        assert_eq!(get(e[1]), "02.12.2026");
        click(Act::Entry);
        assert_eq!(get(e[15]), "");
        click(Act::Nav(2));
        assert_ne!(IsWindowVisible(e[7]), 0);
        access(|a| {
            let b = a.store.load().unwrap();
            assert_eq!(b.profile.as_ref().unwrap()[0], "Erika Musterfrau");
            assert_eq!(b.rows[0].net(), 435);
            assert_eq!(b.rows[0].distance, Some(1375));
            assert_eq!(a.selected(), vec![0])
        });
        click(Act::Nav(0));
        click(Act::Edit(0));
        assert_eq!(get(e[5]), "Übergabe");
        assert_eq!(get(e[15]), "13,75");
        put(e[15], "24.8");
        put(e[4], "30");
        click(Act::Entry);
        access(|a| {
            let r = a.store.load().unwrap().rows.remove(0);
            assert_eq!(r.net(), 450);
            assert_eq!(r.distance, Some(2480));
        });
        DestroyWindow(h);
        APP.with(|cell| *cell.borrow_mut() = None);
    }
}

#[test]
fn strecke_eingabe() {
    for (input, expected) in [
        ("0", 0),
        ("12,5", 1250),
        ("12.50", 1250),
        (" 0,01 ", 1),
        ("99999,99", 9999999),
    ] {
        assert_eq!(parse_km(input), Ok(Some(expected)));
    }
    assert_eq!(parse_km(" "), Ok(None));
    for input in [
        "-3",
        "+4",
        "1.234",
        "3,2,4",
        "9,8.0",
        "1e3",
        "NaN",
        "3 km",
        "100000",
        "0,",
        "99999999999999999999999999",
    ] {
        assert!(parse_km(input).is_err())
    }
}
#[test]
fn strecke_je_firma_und_zeitraum() {
    let b = demo();
    let sum = |last, id| {
        distance_total(
            b.totals(&b.select(Date(2026, 12, 1), Date(2026, 12, last), id))
                .iter()
                .map(|x| x.4),
        )
    };
    assert_eq!(sum(3, None), Some(3730));
    assert_eq!(sum(3, Some(1)), Some(2480));
    assert_eq!(sum(4, Some(2)), Some(2500));
    assert_eq!(sum(3, Some(3)), Some(0));
    assert_eq!(sum(1, Some(3)), None);
    assert_eq!(
        distance_total(std::iter::repeat_n(Some(9999999), 100000)),
        Some(999999900000)
    );
}
#[test]
fn strecke_export() {
    let mut b = demo();
    let ids = b.select(Date(2026, 12, 1), Date(2026, 12, 3), None);
    let csv = b.csv(&ids);
    assert!(csv.lines().next().unwrap().ends_with(";Strecke (km)"));
    assert_eq!(
        csv.lines()
            .skip(1)
            .map(|s| s.rsplit(';').next().unwrap())
            .collect::<Vec<_>>(),
        ["24,80", "12,50", "0,00"]
    );
    let text = pdf::report(&b, &ids, Date(2026, 12, 1), Date(2026, 12, 3), today()).unwrap();
    for s in [
        "Strecke (km)",
        "Strecke gesamt   37,30 km",
        "24,80",
        "12,50",
        "0,00",
    ] {
        let hex: String = s.bytes().map(|c| format!("{c:02X}")).collect();
        assert!(text.contains(&hex));
    }
    b.rows[ids[0]].distance = None;
    assert!(b.csv(&[ids[0]]).lines().last().unwrap().ends_with(';'))
}
#[test]
fn update_von_100_und_rueckweg() {
    let txt="SaarOSS-Zeit-1\t96df68444166f40ef31c84c26f3405485aeeac981aea1a4b7fa0c45ce01fabfb\nA\tErika Musterfrau\t\tHauptstraße 1\t66111 Saarbrücken\t\t\nP\t1\tWerkstatt\nZ\t1\t03.12.2026\t08:00\t16:30\t30\tEintrag vor Update\n";
    let s = scratch();
    fs::create_dir_all(&s.0).unwrap();
    fs::write(s.file(), txt).unwrap();
    let old = s.load().unwrap();
    assert_eq!(old.rows[0].distance, None);
    assert_eq!(old.rows[0].net(), 480);
    assert_eq!(old.encode().unwrap(), txt);
    let mut b = old.clone();
    b.rows[0].distance = Some(3210);
    s.save(&b, &old, false).unwrap();
    assert_eq!(s.load().unwrap(), b);
    assert_eq!(
        fs::read_to_string(
            fs::read_dir(s.backups())
                .unwrap()
                .next()
                .unwrap()
                .unwrap()
                .path()
        )
        .unwrap(),
        txt
    );
    assert!(Book::decode(&b.encode().unwrap().replace("32,10", "32,11")).is_err());
    s.save(&old, &b, false).unwrap();
    assert_eq!(fs::read_to_string(s.file()).unwrap(), txt);
}
#[test]
fn strecke_gemischte_eintraege() {
    let mut b = demo();
    b.rows[0].distance = None;
    b.rows[0].note.clear();
    b.rows[1].distance = Some(0);
    let txt = b.encode().unwrap();
    assert!(txt.starts_with("SaarOSS-Zeit-2"));
    assert_eq!(Book::decode(&txt).unwrap(), b)
}

#[test]
fn windows_symbole() {
    let ico = include_bytes!("zeit.ico");
    assert_eq!(&ico[..6], &[0, 0, 1, 0, 17, 0]);
    for (i, size) in [
        16i32, 20, 24, 28, 32, 36, 40, 44, 48, 56, 60, 64, 72, 80, 96, 128, 256,
    ]
    .into_iter()
    .enumerate()
    {
        let dir = &ico[6 + i * 16..];
        assert_eq!(dir[0], size as u8);
        assert_eq!(dir[1], size as u8);
        let offset = u32::from_le_bytes(dir[12..16].try_into().unwrap()) as usize;
        let pixels = &ico[offset + 40..offset + 40 + (size * size * 4) as usize];
        assert_eq!(pixels[3], 0);
        let mut orange = 0;
        let mut cyan = 0;
        for px in pixels.chunks_exact(4) {
            if px[3] > 160 && px[2] > 208 && px[0] < 80 {
                orange += 1
            }
            if px[3] > 160 && px[0] > 165 && px[1] > 160 && px[2] < 110 {
                cyan += 1
            }
        }
        assert!(orange > 0 && cyan > 0, "{size}");
        unsafe {
            let handle = LoadImageW(GetModuleHandleW(0), 1, 1, size, size, 0);
            assert_ne!(handle, 0);
            DestroyIcon(handle);
        }
    }
}
