#![cfg_attr(not(test), windows_subsystem = "windows")]
mod model;
mod pdf;
mod win;
use model::*;
use std::cell::RefCell;
use win::*;
const BG: u32 = 0xf3f6fa;
const WHITE: u32 = 0xffffff;
const INK: u32 = 0x142945;
const MUT: u32 = 0x536980;
const EDGE: u32 = 0xdce5ee;
const TEAL: u32 = 0x007a72;
const MINT: u32 = 0x67e6cd;
const PALE: u32 = 0xe1f6f1;
const DARK: u32 = 0x10243b;
const COLORS: [u32; 8] = [
    0x09a795, 0x5577dc, 0xf2a343, 0x9c6adb, 0xdf6980, 0x3298ce, 0x658856, 0xb77348,
];
const TABS: [(&str, &str, &str); 5] = [
    (
        "\u{e823}",
        "Zeiterfassung",
        "Einsätze eintragen und Monatsübersicht ansehen",
    ),
    (
        "\u{e821}",
        "Arbeitsplätze",
        "Firmen und Arbeitsplätze verwalten",
    ),
    (
        "\u{e9d2}",
        "Auswertung",
        "Zeiten auswerten, als PDF drucken oder CSV speichern",
    ),
    (
        "\u{e77b}",
        "Mein Profil",
        "Absender für den Arbeitszeitnachweis bearbeiten",
    ),
    (
        "\u{e753}",
        "Sicherungen",
        "Sicherung erstellen oder wiederherstellen",
    ),
];
const LABEL: [&str; 16] = [
    "Arbeitsplatz oder Firma",
    "Datum",
    "Beginn",
    "Ende",
    "Pause (Min.)",
    "Notiz",
    "Arbeitsplatz oder Firma",
    "Von",
    "Bis",
    "Vor- und Nachname",
    "Firma oder Zusatz",
    "Straße und Hausnummer",
    "PLZ und Ort",
    "Telefon",
    "E-Mail",
    "Strecke (km)",
];
const HINT: [&str; 16] = [
    "Name eingeben oder auswählen",
    "TT.MM.JJJJ",
    "08:00",
    "16:30",
    "0",
    "Notiz zum Einsatz (optional)",
    "Neuen Namen eingeben",
    "TT.MM.JJJJ",
    "TT.MM.JJJJ",
    "Max Mustermann",
    "Optional",
    "Musterstraße 1",
    "12345 Musterstadt",
    "Optional",
    "Optional",
    "z. B. 12,5",
];
fn today() -> Date {
    let mut t = [0u16; 8];
    unsafe { GetLocalTime(t.as_mut_ptr()) };
    Date(t[0] as i32, t[1] as i32, t[3] as i32)
}
fn msg(h: H, s: &str, kind: u32) -> i32 {
    unsafe { MessageBoxW(h, z(s).as_ptr(), z("SaarOSS Arbeitszeit").as_ptr(), kind) }
}
fn yes(h: H, s: &str) -> bool {
    msg(h, s, 0x124) == 6
}
fn get(h: H) -> String {
    let mut buf = [0u16; 512];
    let n = unsafe { GetWindowTextW(h, buf.as_mut_ptr(), 512) };
    String::from_utf16_lossy(&buf[..n as usize])
}
fn put(h: H, s: &str) {
    unsafe {
        SetWindowTextW(h, z(s).as_ptr());
    }
}
fn color(id: u32) -> u32 {
    COLORS[(id.saturating_sub(1) as usize) % COLORS.len()]
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Act {
    Nav(usize),
    Info,
    Entry,
    Cancel,
    Prev,
    Next,
    Now,
    Filter,
    Choose,
    Edit(usize),
    Delete(usize),
    Back,
    More,
    Add,
    Rename(u32),
    Remove(u32),
    Unname,
    Apply,
    Pdf,
    Csv,
    Profile,
    Skip,
    Backup,
    Restore,
    Folder,
    Calendar(usize),
    PrevCal,
    NextCal,
    Pick(i32),
    Dismiss,
    Field(usize),
    All,
}
#[derive(Clone)]
struct Hit {
    i: Act,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    tip: String,
}
impl Hit {
    fn holds(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}
struct App {
    hwnd: H,
    ed: [H; 16],
    ef: H,
    fs: i32,
    pos: [Option<(i32, i32, i32, i32)>; 16],
    hits: Vec<Hit>,
    hover: Option<Act>,
    kbd: Option<Act>,
    s: f32,
    book: Book,
    store: Store,
    tab: usize,
    month: Date,
    from: Date,
    to: Date,
    filter: Option<u32>,
    edit: Option<usize>,
    rename: Option<u32>,
    page: usize,
    per: usize,
    status: String,
    cal: Option<(usize, Date)>,
    welcome: bool,
}
impl App {
    fn new(hwnd: H, book: Book, store: Store) -> Self {
        let now = today();
        let welcome = book.profile.is_none();
        let mut ed = [0; 16];
        for i in 0..16 {
            unsafe {
                ed[i] = CreateWindowExW(
                    0,
                    z("EDIT").as_ptr(),
                    z("").as_ptr(),
                    0x40010080,
                    0,
                    0,
                    1,
                    1,
                    hwnd,
                    100 + i as H,
                    GetModuleHandleW(0),
                    0,
                );
                SendMessageW(
                    ed[i],
                    0xc5,
                    match i {
                        1 | 7 | 8 => 10,
                        2 | 3 => 5,
                        4 => 4,
                        5 => 240,
                        _ => 80,
                    },
                    0,
                );
                SendMessageW(ed[i], 0x1501, 0, z(HINT[i]).as_ptr() as H);
            }
        }
        let mut a = Self {
            hwnd,
            ed,
            ef: 0,
            fs: 0,
            pos: [None; 16],
            hits: vec![],
            hover: None,
            kbd: None,
            s: 1.,
            book,
            store,
            tab: if welcome { 3 } else { 0 },
            month: now.first(),
            from: now.first(),
            to: now.last(),
            filter: None,
            edit: None,
            rename: None,
            page: 0,
            per: 1,
            status: String::new(),
            cal: None,
            welcome,
        };
        a.reset();
        a
    }
    fn reset(&mut self) {
        put(self.ed[15], "");
        self.edit = None;
        self.rename = None;
        for (i, s) in [
            "",
            &today().to_string(),
            "",
            "",
            "0",
            "",
            "",
            &self.from.to_string(),
            &self.to.to_string(),
        ]
        .iter()
        .enumerate()
        {
            put(self.ed[i], s)
        }
        for (i, s) in self
            .book
            .profile
            .clone()
            .unwrap_or_default()
            .iter()
            .enumerate()
        {
            put(self.ed[9 + i], s)
        }
    }
    fn field(&self, i: usize) -> String {
        get(self.ed[i]).trim().to_owned()
    }
    fn focus(&mut self, i: usize) {
        unsafe {
            SetFocus(self.ed[i]);
            SendMessageW(self.ed[i], 0xb1, 0, -1);
        }
        self.kbd = Some(Act::Field(i));
    }
    fn row(&self, id: u32) -> Res<Shift> {
        Shift::new(
            id,
            &self.field(1),
            &self.field(2),
            &self.field(3),
            &self.field(4),
            &self.field(5),
        )?
        .with_km(&self.field(15))
    }
    fn commit(&mut self, mut b: Book, s: &str) -> Res<()> {
        b.check()?;
        self.store.save(&b, &self.book, false)?;
        self.book = b;
        self.status = s.into();
        self.page = 0;
        Ok(())
    }
    fn set_range(&mut self, a: Date, b: Date) {
        self.from = a;
        self.to = b;
        put(self.ed[7], &a.to_string());
        put(self.ed[8], &b.to_string());
        self.page = 0
    }
    fn apply(&mut self) -> Res<()> {
        let f = Date::parse(&self.field(7))?;
        let t = Date::parse(&self.field(8))?;
        if f > t {
            return Err("Das Anfangsdatum liegt nach dem Enddatum.".into());
        }
        self.set_range(f, t);
        Ok(())
    }
    fn selected(&self) -> Vec<usize> {
        let (f, t) = if self.tab == 2 {
            (self.from, self.to)
        } else {
            (self.month, self.month.last())
        };
        self.book.select(f, t, self.filter)
    }
    fn choose(&self, act: Act) -> Option<u32> {
        let hit = self.hits.iter().find(|h| h.i == act)?;
        let mut pt = Pt {
            x: (hit.x as f32 * self.s) as i32,
            y: ((hit.y + hit.h) as f32 * self.s) as i32,
        };
        unsafe {
            ClientToScreen(self.hwnd, &mut pt);
            let m = CreatePopupMenu();
            if act == Act::Filter {
                AppendMenuW(m, 0, 1, z("Alle Arbeitsplätze").as_ptr());
            }
            let mut v = self.book.places.iter().collect::<Vec<_>>();
            v.sort_by_key(|(_, n)| n.to_lowercase());
            for (&id, n) in v {
                AppendMenuW(m, 0, (id + 1) as usize, z(&n.replace('&', "&&")).as_ptr());
            }
            let id = TrackPopupMenu(m, 0x180, pt.x, pt.y, 0, self.hwnd, 0);
            DestroyMenu(m);
            if id > 0 {
                Some(id as u32 - 1)
            } else {
                None
            }
        }
    }
    fn draft(&self) -> bool {
        self.edit.is_some()
            || [2, 3, 5, 15].iter().any(|&i| !self.field(i).is_empty())
            || !matches!(self.field(4).as_str(), "" | "0")
    }
    fn profile_dirty(&self) -> bool {
        self.book.profile.clone().unwrap_or_default() != self.profile()
    }
    fn profile(&self) -> [String; 6] {
        std::array::from_fn(|i| self.field(9 + i))
    }
    fn dirty(&self) -> bool {
        self.draft() || !self.field(6).is_empty() || self.profile_dirty()
    }
    fn act(&mut self, a: Act) -> Res<()> {
        use Act::*;
        let h = self.hwnd;
        self.status.clear();
        self.hover = None;
        self.kbd = None;
        match a {
            Nav(n) => {
                if self.welcome {
                    return Ok(());
                }
                if n == 2 && self.tab == 0 {
                    self.set_range(self.month, self.month.last())
                }
                self.tab = n;
                self.page = 0;
            }
            Info => {
                msg(h,"SaarOSS Arbeitszeit 1.1.1  ·  Windows x64\n\nHersteller: SaarOSS.de - Michael Nicola\nProgrammiert von: ChatGPT (OpenAI)\nLizenz: GPL-3.0 Open Source\n\nEntwickelt in Rust. Alle Zeiten und Profildaten bleiben lokal.\n\nStrg+S   Eingaben speichern\nStrg+P   PDF in der Auswertung erstellen\nTab   Zum nächsten Feld oder Schalter\nEsc   Bearbeitung abbrechen\n\nPausen in Minuten. Schichten über Mitternacht werden dem Startdatum zugerechnet. Es zählen die eingegebenen Uhrzeiten ohne Zeitumstellung.",64);
            }
            Field(i) => self.focus(i),
            Choose | Filter => {
                if a == Choose && self.book.places.is_empty() {
                    self.focus(0);
                    self.status =
                        "Gib den ersten Arbeitsplatz direkt ein. Beim Speichern wird er angelegt."
                            .into();
                } else if let Some(id) = self.choose(a) {
                    if a == Choose {
                        put(self.ed[0], &self.book.places[&id]);
                        self.focus(1)
                    } else {
                        self.filter = (id != 0).then_some(id);
                        self.page = 0
                    }
                }
            }
            Prev | Next | Now => {
                self.month = match a {
                    Prev => self.month.month(-1),
                    Next => self.month.month(1),
                    _ => today().first(),
                };
                self.page = 0
            }
            Entry => {
                let mut b = self.book.clone();
                let id = b.place(None, &self.field(0), true)?;
                let r = self.row(id)?;
                let d = r.day;
                if let Some(i) = self.edit {
                    b.rows.remove(i);
                }
                if r.end<r.start&&!yes(h,&format!("Ende am Folgetag?\n\n{}  bis  {}   ·   {} Std. netto\nDie Schicht zählt zum {}.",hm(r.start),r.finish(),hm(r.net()),d)){return Ok(())}
                let note = if let Some(v) = r.distance {
                    format!(
                        "{} Std. und {} km am {} gespeichert.",
                        hm(r.net()),
                        km(v),
                        d
                    )
                } else {
                    format!("{} Std. am {} gespeichert.", hm(r.net()), d)
                };
                b.rows.push(r);
                self.commit(b, &note)?;
                self.edit = None;
                self.month = d.first();
                if self.filter != Some(id) {
                    self.filter = None
                }
                put(self.ed[0], &self.book.places[&id]);
                put(self.ed[1], &d.to_string());
                for i in [2, 3, 5, 15] {
                    put(self.ed[i], "")
                }
                put(self.ed[4], "0");
                self.focus(2);
            }
            Cancel => {
                if !self.draft() || yes(h, "Nicht gespeicherte Eingaben verwerfen?") {
                    self.edit = None;
                    for i in [0, 2, 3, 5, 15] {
                        put(self.ed[i], "")
                    }
                    put(self.ed[1], &today().to_string());
                    put(self.ed[4], "0");
                }
            }
            Edit(i) => {
                if self.draft()
                    && !yes(
                        h,
                        "Aktuelle Eingaben verwerfen und den ausgewählten Eintrag bearbeiten?",
                    )
                {
                    return Ok(());
                }
                let r = &self.book.rows[i];
                for (j, s) in [
                    self.book.places[&r.id].clone(),
                    r.day.to_string(),
                    hm(r.start),
                    hm(r.end),
                    r.pause.to_string(),
                    r.note.clone(),
                ]
                .iter()
                .enumerate()
                {
                    put(self.ed[j], s)
                }
                put(self.ed[15], &r.km_field());
                self.edit = Some(i);
                self.focus(2);
            }
            Delete(i) => {
                let r = &self.book.rows[i];
                if yes(
                    h,
                    &format!(
                        "Diesen Einsatz löschen?\n\n{}\n{}   ·   {} – {}   ·   {} Std.",
                        self.book.places[&r.id],
                        r.day,
                        hm(r.start),
                        r.finish(),
                        hm(r.net())
                    ),
                ) {
                    let mut b = self.book.clone();
                    b.rows.remove(i);
                    self.commit(b, "Eintrag gelöscht. Der vorherige Stand ist gesichert.")?;
                    if self.edit == Some(i) {
                        self.edit = None;
                        for j in [2, 3, 5, 15] {
                            put(self.ed[j], "")
                        }
                        put(self.ed[4], "0");
                    } else {
                        self.edit = self.edit.map(|k| if k > i { k - 1 } else { k })
                    }
                }
            }
            Back => self.page = self.page.saturating_sub(1),
            More => self.page += 1,
            Add => {
                let mut b = self.book.clone();
                let id = b.place(self.rename, &self.field(6), false)?;
                let old = self.book.places.get(&id).cloned();
                if let Some(ref n) = old {
                    if !yes(h,&format!("„{n}“ in „{}“ umbenennen?\nDie Änderung gilt auch für alle zugehörigen Zeiten.",b.places[&id])){return Ok(())}
                }
                self.commit(b, "Arbeitsplatz gespeichert.")?;
                if old.is_some_and(|s| s.to_lowercase() == self.field(0).to_lowercase()) {
                    put(self.ed[0], &self.book.places[&id])
                }
                self.rename = None;
                put(self.ed[6], "");
                self.focus(6)
            }
            Rename(i) => {
                if !self.field(6).is_empty()
                    && self.rename != Some(i)
                    && !yes(h, "Nicht gespeicherte Namenseingabe verwerfen?")
                {
                    return Ok(());
                }
                put(self.ed[6], &self.book.places[&i]);
                self.rename = Some(i);
                self.focus(6)
            }
            Unname => {
                self.rename = None;
                put(self.ed[6], "");
            }
            Remove(i) => {
                let mut b = self.book.clone();
                b.remove(i)?;
                if yes(
                    h,
                    &format!("„{}“ aus der Liste entfernen?", self.book.places[&i]),
                ) {
                    let n = self.book.places[&i].clone();
                    self.commit(b, "Arbeitsplatz entfernt.")?;
                    if self.filter == Some(i) {
                        self.filter = None
                    }
                    if self.rename == Some(i) {
                        self.rename = None;
                        put(self.ed[6], "")
                    }
                    if self.field(0) == n {
                        put(self.ed[0], "")
                    }
                }
            }
            Apply => self.apply()?,
            All => {
                if let (Some(first), Some(last)) = (self.book.rows.last(), self.book.rows.first()) {
                    self.set_range(first.day, last.day)
                } else {
                    self.set_range(today().first(), today().last())
                }
            }
            Csv | Pdf => {
                self.apply()?;
                let ids = self.selected();
                if ids.is_empty() {
                    return Err("Im ausgewählten Zeitraum gibt es keine passenden Einträge.".into());
                }
                if a == Pdf && self.profile_dirty() {
                    return Err(
                        "Bitte die Änderungen unter „Mein Profil“ vor dem PDF-Export speichern."
                            .into(),
                    );
                }
                if a==Pdf&&self.profile()[0].is_empty()&&!yes(h,"Es ist kein Name gespeichert. Möchtest du die PDF trotzdem erstellen?\n\nUnter „Mein Profil“ kannst du deine Angaben ergänzen."){return Ok(())}
                let (ext, txt) = if a == Pdf {
                    (
                        "pdf",
                        pdf::report(&self.book, &ids, self.from, self.to, today())?,
                    )
                } else {
                    ("csv", self.book.csv(&ids))
                };
                if let Some(p) = dialog(
                    h,
                    true,
                    ext,
                    &format!("Arbeitszeit_{}_bis_{}.{}", self.from, self.to, ext),
                    None,
                )? {
                    newfile(&p, &txt)?;
                    self.status = format!("Gespeichert unter {}", p.display());
                    if a == Pdf {
                        open(h, &p)?
                    }
                }
            }
            Profile | Skip => {
                if a == Skip
                    && self.profile_dirty()
                    && !yes(h, "Ohne die eingegebenen Profildaten fortfahren?")
                {
                    return Ok(());
                }
                let mut b = self.book.clone();
                b.profile = Some(if a == Skip {
                    Default::default()
                } else {
                    self.profile()
                });
                self.commit(
                    b,
                    if a == Skip {
                        "Profil später unter „Mein Profil“ ergänzen."
                    } else {
                        "Profil gespeichert. Die Angaben erscheinen im PDF-Nachweis."
                    },
                )?;
                if self.welcome {
                    self.welcome = false;
                    self.tab = 0;
                    self.reset()
                }
            }
            Backup => {
                if let Some(p) = dialog(
                    h,
                    true,
                    "saz",
                    &format!("Arbeitszeit_{}.saz", today()),
                    None,
                )? {
                    newfile(&p, &self.book.encode()?)?;
                    if read(&p)? != self.book {
                        return Err("Sicherung konnte nicht bestätigt werden.".into());
                    }
                    self.status = "Sicherung gespeichert und erfolgreich geprüft.".into()
                }
            }
            Restore => {
                if let Some(p) = dialog(h, false, "saz", "", Some(&self.store.backups()))? {
                    let b = read(&p)?;
                    if yes(h,&format!("Gespeicherte Daten einschließlich Profil ersetzen?\n\nDatei: {}\n{} Arbeitsplätze, {} Einträge\n\nDer aktuelle Stand wird vorher gesichert. Ungespeicherte Eingaben gehen verloren.",p.display(),b.places.len(),b.rows.len())){
 self.commit(b,"Daten wiederhergestellt.")?;self.filter=None;self.month=self.book.rows.first().map_or(today(),|r|r.day).first();self.set_range(self.month,self.month.last());self.reset();self.tab=0;
 }
                }
            }
            Folder => {
                std::fs::create_dir_all(self.store.backups()).map_err(|e| e.to_string())?;
                open(h, &self.store.backups())?
            }
            Calendar(i) => {
                self.cal = Some((
                    i,
                    Date::parse(&self.field(i))
                        .unwrap_or_else(|_| today())
                        .first(),
                ))
            }
            PrevCal | NextCal => {
                if let Some((i, d)) = self.cal {
                    self.cal = Some((i, d.month(if a == PrevCal { -1 } else { 1 })))
                }
            }
            Pick(n) => {
                if let Some((i, mut d)) = self.cal {
                    d.2 = n;
                    put(self.ed[i], &d.to_string());
                    self.cal = None
                }
            }
            Dismiss => self.cal = None,
        }
        Ok(())
    }
}
mod ui;

thread_local! {static APP:RefCell<Option<App>>=const{RefCell::new(None)};}
fn access<T: Default>(f: impl FnOnce(&mut App) -> T) -> T {
    APP.with(|a| {
        if let Ok(mut g) = a.try_borrow_mut() {
            if let Some(v) = g.as_mut() {
                return f(v);
            }
        }
        T::default()
    })
}
impl App {
    fn layout(&mut self, c: &Canvas) {
        unsafe {
            let size = c.px(16);
            if size != self.fs {
                let f = font(size, false, false);
                for &e in &self.ed {
                    SendMessageW(e, 0x30, f as usize, 0);
                }
                if self.ef != 0 {
                    DeleteObject(self.ef);
                }
                self.ef = f;
                self.fs = size
            }
            for (i, &e) in self.ed.iter().enumerate() {
                if let Some((x, y, w, h)) = self.pos[i] {
                    MoveWindow(e, c.px(x), c.px(y), c.px(w), c.px(h), 1);
                    ShowWindow(e, 5);
                } else {
                    ShowWindow(e, 0);
                }
            }
        }
    }
    fn hit_at(&self, l: H) -> Option<Act> {
        let x = (l as i16 as f32 / self.s) as i32;
        let y = ((l >> 16) as i16 as f32 / self.s) as i32;
        self.hits.iter().rev().find(|h| h.holds(x, y)).map(|h| h.i)
    }
    fn perform(&mut self, a: Act) {
        if let Err(e) = self.act(a) {
            msg(self.hwnd, &e, 0x30);
        }
        unsafe {
            InvalidateRect(self.hwnd, 0, 0);
        }
    }
    fn key(&mut self, key: usize) -> bool {
        unsafe {
            let ctrl = GetKeyState(17) < 0;
            let focus = GetFocus();
            let field = self.ed.iter().position(|&e| e == focus);
            let mut current = field.map(Act::Field).or(self.kbd);
            if key == 9 {
                let mut v = vec![];
                for hit in &self.hits {
                    if !v.contains(&hit.i) {
                        v.push(hit.i)
                    }
                }
                if v.is_empty() {
                    return true;
                }
                let back = GetKeyState(16) < 0;
                let i = v.iter().position(|a| Some(*a) == current).map_or(0, |i| {
                    if back {
                        (i + v.len() - 1) % v.len()
                    } else {
                        (i + 1) % v.len()
                    }
                });
                current = Some(v[i]);
                self.hover = None;
                self.kbd = current;
                if let Act::Field(i) = v[i] {
                    self.focus(i)
                } else {
                    SetFocus(self.hwnd);
                }
                InvalidateRect(self.hwnd, 0, 0);
                return true;
            }
            if key == 27 {
                if self.cal.is_some() {
                    self.perform(Act::Dismiss)
                } else if self.tab == 0 {
                    self.perform(Act::Cancel)
                } else if self.tab == 1 {
                    self.perform(Act::Unname)
                }
                return true;
            }
            if ctrl && key == 65 && field.is_some() {
                SendMessageW(focus, 0xb1, 0, -1);
                return true;
            }
            if self.cal.is_none() && ctrl && key == 80 && self.tab == 2 {
                self.perform(Act::Pdf);
                return true;
            }
            if key == 13 || ctrl && key == 83 || key == 32 && field.is_none() {
                let a = if key != 83
                    && field.is_none()
                    && current.is_some()
                    && self.hits.iter().any(|h| Some(h.i) == current)
                {
                    current
                } else if self.cal.is_none() {
                    match self.tab {
                        0 => Some(Act::Entry),
                        1 => Some(Act::Add),
                        2 => Some(Act::Apply),
                        3 => Some(Act::Profile),
                        _ => None,
                    }
                } else {
                    None
                };
                if let Some(a) = a {
                    self.perform(a)
                }
                return true;
            }
            false
        }
    }
}
extern "system" fn proc(h: H, m: u32, w: usize, l: H) -> H {
    unsafe {
        match m {
            2 => {
                for kind in [0, 1] {
                    let old = SendMessageW(h, 0x80, kind, 0);
                    if old != 0 {
                        DestroyIcon(old);
                    }
                }
                PostQuitMessage(0);
                0
            }
            0x24 => {
                let mm = &mut *(l as *mut MinMax);
                mm.min = Pt {
                    x: 895.min(GetSystemMetrics(0) - 15),
                    y: 600.min(GetSystemMetrics(1) - 55),
                };
                0
            }
            0x10 => {
                if access(|a| {
                    a.dirty() && !yes(h, "Es gibt ungespeicherte Eingaben. Trotzdem schließen?")
                }) {
                    return 0;
                }
                DefWindowProcW(h, m, w, l)
            }
            0x14 => 1,
            0xf => {
                let mut p: Paint = std::mem::zeroed();
                let dc = BeginPaint(h, &mut p);
                let mut r = Rect::default();
                GetClientRect(h, &mut r);
                if r.r > 0 && r.b > 0 {
                    access(|a| {
                        let scale = (GetDpiForSystem() as f32 / 96.)
                            .min(r.r as f32 / 1120.)
                            .min(r.b as f32 / 704.)
                            .max(0.35);
                        let mut c = Canvas::new(dc, r.r, r.b, scale);
                        a.draw(&mut c);
                        a.layout(&c);
                        BitBlt(dc, 0, 0, r.r, r.b, c.dc, 0, 0, 0xcc0020);
                    });
                }
                EndPaint(h, &mut p);
                0
            }
            0x111 => {
                let kind = w >> 16;
                if matches!(kind, 0x300 | 0x100 | 0x200) {
                    if kind == 0x300 {
                        access(|a| a.status.clear());
                    }
                    InvalidateRect(h, 0, 0);
                }
                0
            }
            0x133 => {
                SetTextColor(w as H, 0x452914);
                GetStockObject(0)
            }
            0x200 => {
                access(|a| {
                    let next = a.hit_at(l);
                    if next != a.hover {
                        a.hover = next;
                        InvalidateRect(h, 0, 0);
                    }
                    if next.is_some() {
                        SetCursor(LoadCursorW(0, 32649));
                    }
                });
                0
            }
            0x201 => {
                access(|a| {
                    let act = a.hit_at(l);
                    SetFocus(h);
                    a.kbd = None;
                    if let Some(i) = act {
                        a.perform(i)
                    } else if a.cal.is_some() {
                        a.perform(Act::Dismiss)
                    }
                    InvalidateRect(h, 0, 0);
                });
                0
            }
            0x20a => {
                access(|a| {
                    if a.cal.is_none() && matches!(a.tab, 0..=2) {
                        if (w >> 16) as i16 > 0 {
                            a.page = a.page.saturating_sub(1)
                        } else {
                            a.page += 1
                        }
                        InvalidateRect(h, 0, 0);
                    }
                });
                0
            }
            0x113 => {
                InvalidateRect(h, 0, 0);
                0
            }
            _ => DefWindowProcW(h, m, w, l),
        }
    }
}
fn start_gdi() {
    unsafe {
        SetProcessDPIAware();
        let mut t = 0;
        let params = [1usize, 0, 0, 0];
        assert_eq!(GdiplusStartup(&mut t, params.as_ptr(), 0), 0);
    }
}
fn window() -> H {
    unsafe {
        let inst = GetModuleHandleW(0);
        let name = z("SaarOSSArbeitszeit100");
        let cls = Class {
            style: 3,
            proc,
            ce: 0,
            we: 0,
            inst,
            icon: LoadIconW(inst, 1),
            cursor: LoadCursorW(0, 32512),
            bg: 0,
            menu: 0,
            name: name.as_ptr(),
        };
        RegisterClassW(&cls);
        let s = GetDpiForSystem() as f32 / 96.;
        let sw = GetSystemMetrics(0);
        let sh = GetSystemMetrics(1);
        let w = ((1260. * s) as i32).min(sw - 24);
        let ht = ((850. * s) as i32).min(sh - 80);
        let window = CreateWindowExW(
            0,
            name.as_ptr(),
            z("SaarOSS Arbeitszeit").as_ptr(),
            0x02cf0000,
            (sw - w) / 2,
            (sh - ht) / 2 - 15,
            w,
            ht,
            0,
            0,
            inst,
            0,
        );
        if window != 0 {
            for (kind, metric) in [(0, 49), (1, 11)] {
                let size = GetSystemMetrics(metric);
                let icon = LoadImageW(inst, 1, 1, size, size, 0);
                if icon != 0 {
                    SendMessageW(window, 0x80, kind, icon);
                }
            }
        }
        window
    }
}
fn run() -> Res<()> {
    start_gdi();
    unsafe {
        let lock = CreateMutexW(0, 0, z("Local\\SaarOSS-Arbeitszeit-49AA7FF6").as_ptr());
        if lock == 0 || GetLastError() == 183 {
            return Err(
                "SaarOSS Arbeitszeit läuft bereits oder konnte nicht exklusiv gestartet werden."
                    .into(),
            );
        }
        let store = Store(
            std::env::var_os("LOCALAPPDATA")
                .map(std::path::PathBuf::from)
                .ok_or("Kein lokales Profil verfügbar.")?
                .join("SaarOSS")
                .join("Arbeitszeit"),
        );
        let book = match store.load() {
            Ok(b) => b,
            Err(e) => {
                if !yes(0,&format!("Der aktuelle Datenstand ist nicht lesbar.\n{e}\n\nEine Sicherung auswählen?")){return Ok(())}
                let Some(p) = dialog(0, false, "saz", "", Some(&store.backups()))? else {
                    return Ok(());
                };
                let b = read(&p)?;
                if !yes(0,&format!("{} Einsätze und das gespeicherte Profil wiederherstellen? Der beschädigte Stand wird separat aufbewahrt.",b.rows.len())){return Ok(())}
                store.save(&b, &Book::default(), true)?;
                b
            }
        };
        let h = window();
        if h == 0 {
            return Err("Das Fenster konnte nicht geöffnet werden.".into());
        }
        let app = App::new(h, book, store);
        if app.ed.contains(&0) {
            return Err("Eingabefelder sind nicht verfügbar.".into());
        }
        APP.with(|a| *a.borrow_mut() = Some(app));
        ShowWindow(h, 5);
        SetTimer(h, 1, 60000, 0);
        let mut m = Msg::default();
        while GetMessageW(&mut m, 0, 0, 0) > 0 {
            if m.msg == 0x100 && access(|a| a.key(m.w)) {
                continue;
            }
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        Ok(())
    }
}
fn main() {
    if let Err(e) = run() {
        msg(0, &e, 0x10);
    }
}
#[cfg(test)]
mod tests;
