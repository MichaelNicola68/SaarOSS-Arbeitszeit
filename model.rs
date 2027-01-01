use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
pub type Res<T> = Result<T, String>;
pub const MONTH: [&str; 12] = [
    "Januar",
    "Februar",
    "März",
    "April",
    "Mai",
    "Juni",
    "Juli",
    "August",
    "September",
    "Oktober",
    "November",
    "Dezember",
];
pub const DAY: [&str; 7] = [
    "Montag",
    "Dienstag",
    "Mittwoch",
    "Donnerstag",
    "Freitag",
    "Samstag",
    "Sonntag",
];
#[derive(Copy, Clone, PartialOrd, Ord, PartialEq, Eq, Debug)]
pub struct Date(pub i32, pub i32, pub i32);
impl Date {
    pub fn days(self) -> i32 {
        let y = self.0;
        match self.1 {
            2 => 28 + i32::from(y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)),
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        }
    }
    pub fn first(self) -> Self {
        Self(self.0, self.1, 1)
    }
    pub fn last(self) -> Self {
        Self(self.0, self.1, self.days())
    }
    pub fn month(self, offset: i32) -> Self {
        let k = (self.0 * 12 + self.1 - 1 + offset).clamp(1900 * 12, 2200 * 12 - 1);
        Self(k / 12, k % 12 + 1, 1)
    }
    pub fn title(self) -> String {
        format!("{} {}", MONTH[(self.1 - 1) as usize], self.0)
    }
    pub fn serial(self) -> i32 {
        let y = self.0 - 1;
        y * 365 + y / 4 - y / 100
            + y / 400
            + (1..self.1).map(|m| Self(self.0, m, 1).days()).sum::<i32>()
            + self.2
            - 1
    }
    pub fn weekday(self) -> usize {
        (self.serial() % 7) as usize
    }
    pub fn parse(s: &str) -> Res<Self> {
        let err = "Datum bitte als TT.MM.JJJJ eingeben (1900 bis 2199).";
        let v = s
            .trim()
            .split('.')
            .map(|x| x.parse::<i32>())
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| err)?;
        if v.len() != 3 {
            return Err(err.into());
        }
        let d = Self(v[2], v[1], v[0]);
        if !(1900..2200).contains(&d.0)
            || !(1..=12).contains(&d.1)
            || !(1..=d.days()).contains(&d.2)
        {
            return Err(err.into());
        }
        Ok(d)
    }
}
impl std::fmt::Display for Date {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{:02}.{:02}.{}", self.2, self.1, self.0)
    }
}
pub fn hm(t: i32) -> String {
    format!("{:02}:{:02}", t / 60, t % 60)
}
pub fn time(s: &str) -> Res<i32> {
    let s = s.trim();
    let err = "Uhrzeit bitte als HH:MM eingeben, z. B. 08:15.";
    let (h, m) = if let Some((a, b)) = s.split_once(':') {
        (a, b)
    } else if s.is_ascii() && (3..=4).contains(&s.len()) {
        s.split_at(s.len() - 2)
    } else {
        (s, "00")
    };
    if !(1..=2).contains(&h.len())
        || m.len() != 2
        || !h.bytes().chain(m.bytes()).all(|b| b.is_ascii_digit())
    {
        return Err(err.into());
    }
    let h: i32 = h.parse().map_err(|_| err)?;
    let m: i32 = m.parse().map_err(|_| err)?;
    if h > 23 || m > 59 {
        return Err(err.into());
    }
    Ok(h * 60 + m)
}
fn label(s: &str, n: usize) -> Res<String> {
    let s = s.trim();
    if s.is_empty() || s.chars().count() > n || s.chars().any(|c| c.is_control()) {
        return Err(format!(
            "Bitte einen Namen mit 1 bis {n} Zeichen ohne Steuerzeichen eingeben."
        ));
    }
    Ok(s.into())
}
// Distances in hundredths of a kilometre (10 m). Missing differs from an explicit zero.
pub fn parse_km(s: &str) -> Res<Option<u64>> {
    let s = s.trim();
    if s.is_empty() {
        return Ok(None);
    }
    let err="Strecke bitte in km von 0 bis 99999,99 eingeben, z. B. 12,5. Maximal zwei Nachkommastellen, ohne Tausendertrennzeichen.";
    let (whole, frac) = match s.split_once([',', '.']) {
        Some((_, "")) => return Err(err.into()),
        Some(v) => v,
        None => (s, ""),
    };
    if whole.is_empty()
        || frac.len() > 2
        || !whole
            .bytes()
            .chain(frac.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return Err(err.into());
    }
    let n = whole.parse::<u64>().map_err(|_| err)?;
    if n > 99999 {
        return Err(err.into());
    }
    let f = if frac.is_empty() {
        0
    } else {
        frac.parse::<u64>().map_err(|_| err)?
    };
    Ok(Some(n * 100 + if frac.len() == 1 { 10 * f } else { f }))
}
pub fn km(v: u64) -> String {
    format!("{},{:02}", v / 100, v % 100)
}
pub fn km_label(v: Option<u64>) -> String {
    v.map_or_else(|| "–".into(), |x| format!("{} km", km(x)))
}
pub fn distance_total(items: impl Iterator<Item = Option<u64>>) -> Option<u64> {
    items.flatten().reduce(|a, b| a + b)
}
#[derive(Clone, Debug, PartialEq)]
pub struct Shift {
    pub id: u32,
    pub day: Date,
    pub start: i32,
    pub end: i32,
    pub pause: i32,
    pub note: String,
    pub distance: Option<u64>,
}
impl Shift {
    pub fn new(id: u32, d: &str, a: &str, b: &str, p: &str, n: &str) -> Res<Self> {
        let day = Date::parse(d)?;
        let start = time(a)?;
        let end = time(b)?;
        let pause = if p.trim().is_empty() {
            0
        } else {
            p.trim()
                .parse::<i32>()
                .map_err(|_| "Pause bitte in ganzen Minuten angeben.")?
        };
        if start == end {
            return Err("Beginn und Ende müssen sich unterscheiden.".into());
        }
        if n.chars().count() > 240 || n.chars().any(|c| c.is_control()) {
            return Err("Die Notiz darf bis zu 240 Zeichen ohne Zeilenumbrüche enthalten.".into());
        }
        let s = Self {
            id,
            day,
            start,
            end,
            pause,
            note: n.trim().into(),
            distance: None,
        };
        if !(0..s.gross()).contains(&pause) {
            return Err(
                "Die Pause muss kürzer als der Einsatz sein und darf nicht negativ sein.".into(),
            );
        }
        Ok(s)
    }
    pub fn with_km(mut self, raw: &str) -> Res<Self> {
        self.distance = parse_km(raw)?;
        Ok(self)
    }
    pub fn km_field(&self) -> String {
        self.distance.map(km).unwrap_or_default()
    }
    pub fn gross(&self) -> i32 {
        (self.end - self.start).rem_euclid(1440)
    }
    pub fn net(&self) -> i32 {
        self.gross() - self.pause
    }
    fn begin(&self) -> i32 {
        self.day.serial() * 1440 + self.start
    }
    pub fn finish(&self) -> String {
        format!(
            "{}{}",
            hm(self.end),
            if self.end < self.start { " +1" } else { "" }
        )
    }
}
#[derive(Default, Clone, PartialEq, Debug)]
pub struct Book {
    pub profile: Option<[String; 6]>,
    pub places: BTreeMap<u32, String>,
    pub rows: Vec<Shift>,
}
impl Book {
    pub fn place(&mut self, old: Option<u32>, name: &str, reuse: bool) -> Res<u32> {
        let n = label(name, 80)?;
        if let Some((&id, _)) = self
            .places
            .iter()
            .find(|(_, s)| s.to_lowercase() == n.to_lowercase())
        {
            if old != Some(id) {
                return if reuse {
                    Ok(id)
                } else {
                    Err("Dieser Arbeitsplatz existiert bereits.".into())
                };
            }
        }
        let id = old.unwrap_or_else(|| self.places.keys().next_back().copied().unwrap_or(0) + 1);
        if id > 1000000 || self.places.len() >= 10000 && old.is_none() {
            return Err("Die maximale Anzahl an Arbeitsplätzen ist erreicht.".into());
        }
        self.places.insert(id, n);
        Ok(id)
    }
    pub fn remove(&mut self, id: u32) -> Res<()> {
        if self.rows.iter().any(|s| s.id == id) {
            return Err("Dieser Arbeitsplatz wird in der Zeiterfassung verwendet. Du kannst ihn umbenennen.".into());
        }
        self.places.remove(&id);
        Ok(())
    }
    pub fn check(&mut self) -> Res<()> {
        if self.rows.len() > 100000 || self.places.len() > 10000 {
            return Err("Zu viele Datensätze.".into());
        }
        self.rows.sort_by_key(|s| std::cmp::Reverse(s.begin()));
        for w in self.rows.windows(2) {
            let (a, b) = (&w[1], &w[0]);
            if a.begin() + a.gross() > b.begin() {
                return Err(format!("Diese Zeiten überschneiden sich:\n\n{}   {} – {}   ·   {}\n{}   {} – {}   ·   {}\n\nBitte prüfe Beginn und Ende.",a.day,hm(a.start),a.finish(),self.places[&a.id],b.day,hm(b.start),b.finish(),self.places[&b.id]));
            }
        }
        Ok(())
    }
    pub fn select(&self, from: Date, to: Date, place: Option<u32>) -> Vec<usize> {
        self.rows
            .iter()
            .enumerate()
            .filter(|(_, r)| r.day >= from && r.day <= to && place.is_none_or(|id| r.id == id))
            .map(|(i, _)| i)
            .collect()
    }
    pub fn totals(&self, rows: &[usize]) -> Vec<(u32, i32, i32, usize, Option<u64>)> {
        let mut v = BTreeMap::new();
        for &i in rows {
            let r = &self.rows[i];
            let x = v.entry(r.id).or_insert((r.id, 0, 0, 0, None));
            x.1 += r.net();
            x.2 += r.pause;
            x.3 += 1;
            if let Some(value) = r.distance {
                x.4 = Some(x.4.unwrap_or_default() + value)
            }
        }
        let mut v: Vec<_> = v.into_values().collect();
        v.sort_by_key(|x| std::cmp::Reverse(x.1));
        v
    }
    pub fn csv(&self, rows: &[usize]) -> String {
        fn q(s: &str) -> String {
            let pre = if s
                .trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
                .starts_with(['=', '+', '-', '@'])
            {
                "'"
            } else {
                ""
            };
            format!("\"{pre}{}\"", s.replace('"', "\"\""))
        }
        let mut s=String::from("\u{feff}Datum;Arbeitsplatz oder Firma;Beginn;Ende;Folgetag;Pause (Min.);Netto (Std:Min);Netto (Min.);Dezimalstunden;Notiz;Strecke (km)\r\n");
        for &i in rows.iter().rev() {
            let r = &self.rows[i];
            s += &format!(
                "{};{};{};{};{};{};{};{};{};{};{}\r\n",
                r.day,
                q(&self.places[&r.id]),
                hm(r.start),
                hm(r.end),
                if r.end < r.start { "Ja" } else { "Nein" },
                r.pause,
                hm(r.net()),
                r.net(),
                format!("{:.2}", r.net() as f64 / 60.).replace('.', ","),
                q(&r.note),
                r.km_field()
            )
        }
        s
    }
    pub fn encode(&self) -> Res<String> {
        let mut body = String::new();
        if let Some(fields) = &self.profile {
            if fields
                .iter()
                .any(|v| v.chars().count() > 80 || v.chars().any(|c| c.is_control()))
            {
                return Err("Bitte die Profildaten prüfen.".into());
            }
            body += &format!("A\t{}\n", fields.join("\t"))
        }

        for (id, n) in &self.places {
            body += &format!("P\t{id}\t{n}\n")
        }
        let version = if self.rows.iter().any(|r| r.distance.is_some()) {
            2
        } else {
            1
        };
        for r in &self.rows {
            body += &format!(
                "Z\t{}\t{}\t{}\t{}\t{}\t{}{}",
                r.id,
                r.day,
                hm(r.start),
                hm(r.end),
                r.pause,
                r.note,
                if version == 2 {
                    format!("\t{}", r.km_field())
                } else {
                    String::new()
                }
            );
            body.push('\n');
        }
        if body.len() > 64000000 {
            return Err("Datei zu groß.".into());
        }
        Ok(format!(
            "SaarOSS-Zeit-{version}\t{}\n{body}",
            digest(body.as_bytes())?
        ))
    }
    pub fn decode(txt: &str) -> Res<Self> {
        let err = "Diese Datei ist keine gültige Sicherung von SaarOSS Arbeitszeit.";
        let (head, body) = txt.split_once('\n').ok_or(err)?;
        let version = if head.starts_with("SaarOSS-Zeit-2\t") {
            2
        } else {
            1
        };
        if head != format!("SaarOSS-Zeit-{version}\t{}", digest(body.as_bytes())?) {
            return Err(
                "Dateiformat oder SHA-256-Prüfsumme ungültig. Die Daten bleiben unverändert."
                    .into(),
            );
        }
        let mut b = Book::default();
        let mut unique = BTreeSet::new();
        for line in body.lines() {
            let parts: Vec<_> = line.split('\t').collect();
            if let ["A", a, c, d, e, f, g] = parts.as_slice() {
                let fields = [*a, *c, *d, *e, *f, *g].map(str::to_string);
                if b.profile.is_some()
                    || fields
                        .iter()
                        .any(|v| v.chars().count() > 80 || v.chars().any(|c| c.is_control()))
                {
                    return Err(err.into());
                }
                b.profile = Some(fields);
                continue;
            }
            let k = parts.get(1).ok_or(err)?.parse::<u32>().map_err(|_| err)?;
            if !(1..=1000000).contains(&k) {
                return Err(err.into());
            }
            match parts.as_slice() {
                ["P", _, n] if !b.places.contains_key(&k) && b.places.len() < 10000 => {
                    let name = label(n, 80)?;
                    if !unique.insert(name.to_lowercase()) {
                        return Err(err.into());
                    }
                    b.places.insert(k, name);
                }
                ["Z", _, d, a, z, p, n, dist]
                    if version == 2 && b.places.contains_key(&k) && b.rows.len() < 100000 =>
                {
                    b.rows.push(Shift::new(k, d, a, z, p, n)?.with_km(dist)?)
                }
                ["Z", _, d, a, z, p, n]
                    if version == 1 && b.places.contains_key(&k) && b.rows.len() < 100000 =>
                {
                    b.rows.push(Shift::new(k, d, a, z, p, n)?)
                }
                _ => return Err(err.into()),
            }
        }
        b.check()?;
        Ok(b)
    }
}
#[link(name = "bcrypt")]
extern "system" {
    fn BCryptOpenAlgorithmProvider(h: *mut isize, id: *const u16, impl_: *const u16, f: u32)
        -> i32;
    fn BCryptHash(
        h: isize,
        secret: *const u8,
        l: u32,
        input: *const u8,
        n: u32,
        out: *mut u8,
        len: u32,
    ) -> i32;
    fn BCryptCloseAlgorithmProvider(h: isize, f: u32) -> i32;
}
fn digest(bytes: &[u8]) -> Res<String> {
    let mut h = 0;
    let mut buf = [0u8; 32];
    let err = "SHA-256 nicht verfügbar.";
    unsafe {
        if BCryptOpenAlgorithmProvider(
            &mut h,
            "SHA256\0".encode_utf16().collect::<Vec<_>>().as_ptr(),
            std::ptr::null(),
            0,
        ) != 0
        {
            return Err(err.into());
        }
        let status = BCryptHash(
            h,
            std::ptr::null(),
            0,
            bytes.as_ptr(),
            bytes.len() as u32,
            buf.as_mut_ptr(),
            32,
        );
        BCryptCloseAlgorithmProvider(h, 0);
        if status != 0 {
            return Err(err.into());
        }
    }
    Ok(buf.iter().map(|b| format!("{b:02x}")).collect())
}
pub fn read(p: &Path) -> Res<Book> {
    use std::io::Read;
    let mut buf = Vec::new();
    fs::File::open(p)
        .and_then(|f| f.take(64000101).read_to_end(&mut buf))
        .map_err(|e| e.to_string())?;
    if buf.len() > 64000100 {
        return Err("Datei zu groß.".into());
    }
    Book::decode(std::str::from_utf8(&buf).map_err(|_| "Die Datei enthält ungültigen Text.")?)
}
pub fn newfile(p: &Path, txt: &str) -> Res<()> {
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(p)
        .map_err(|e| format!("Bitte einen neuen Dateinamen wählen.\n{e}"))?;
    f.write_all(txt.as_bytes())
        .and_then(|_| f.sync_all())
        .map_err(|e| e.to_string())
}
pub struct Store(pub PathBuf);
impl Store {
    pub fn file(&self) -> PathBuf {
        self.0.join("Arbeitszeit.saz")
    }
    pub fn backups(&self) -> PathBuf {
        self.0.join("Sicherungen")
    }
    pub fn load(&self) -> Res<Book> {
        if self.file().try_exists().map_err(|e| e.to_string())? {
            read(&self.file())
        } else {
            Ok(Book::default())
        }
    }
    pub fn save(&self, b: &Book, old: &Book, repair: bool) -> Res<()> {
        let data = b.encode()?;
        let dir = self.backups();
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let t = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_nanos();
        let tmp = self.0.join(format!("Neu-{t}.tmp"));
        newfile(&tmp, &data)?;
        if read(&tmp)? != *b {
            return Err("Kontrolle vor dem Speichern fehlgeschlagen.".into());
        }
        if !repair && self.load()? != *old {
            return Err(
                "Der Datenbestand wurde außerhalb des Programms geändert. Bitte neu starten."
                    .into(),
            );
        }
        if self.file().try_exists().map_err(|e| e.to_string())? {
            let backup = dir.join(format!(
                "{}-{t}.saz",
                if repair { "Defekt" } else { "Stand" }
            ));
            fs::copy(self.file(), &backup).map_err(|e| e.to_string())?;
            if !repair && read(&backup)? != *old {
                return Err("Sicherung konnte nicht bestätigt werden.".into());
            }
        }
        fs::rename(&tmp, self.file()).map_err(|e| e.to_string())?;
        if let Ok(files) = fs::read_dir(&dir) {
            let mut list: Vec<_> = files
                .flatten()
                .map(|f| f.path())
                .filter(|p| {
                    p.file_name().and_then(|s| s.to_str()).is_some_and(|s| {
                        s.strip_prefix("Stand-")
                            .and_then(|s| s.strip_suffix(".saz"))
                            .is_some_and(|n| n.len() == 19 && n.bytes().all(|c| c.is_ascii_digit()))
                    })
                })
                .collect();
            list.sort();
            let count = list.len().saturating_sub(30);
            for p in list.into_iter().take(count) {
                let _ = fs::remove_file(p);
            }
        }
        Ok(())
    }
}
