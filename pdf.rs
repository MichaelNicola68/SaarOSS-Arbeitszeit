//! A4 report with standard PDF fonts and selectable text. All user strings are hex encoded.
use super::model::*;
use std::fmt::Write;
const NAVY: &str = "0.07 0.145 0.235";
const GRAY: &str = "0.29 0.37 0.45";
const GREEN: &str = "0 0.42 0.38";
const WHITE: &str = "1 1 1";
const LIGHT: &str = "0.90 0.96 0.95";
const RULE: &str = "0.83 0.88 0.90";
fn ansi(c: char) -> Res<u8> {
    if (' '..='~').contains(&c) || (' '..='ÿ').contains(&c) {
        return Ok(c as u8);
    }
    "€\0‚ƒ„…†‡ˆ‰Š‹Œ\0Ž\0\0‘’“”•–—˜™š›œ\0žŸ".chars().position(|k|k==c).map(|p|128+p as u8).ok_or_else(||format!("Das Zeichen „{c}“ ist in der PDF-Standardschrift nicht verfügbar. Bitte ersetze es oder nutze den CSV-Export."))
}
fn lines(s: &str, units: f32) -> Vec<String> {
    let mut v = vec![];
    let mut w = 0.;
    let mut line = String::new();
    for c in s.chars() {
        let dw = match c {
            ' ' | '.' | ',' | 'i' | 'l' | ':' | '!' => 0.30,
            't' | 'I' | '-' | 'j' | 'r' | 'f' => 0.41,
            'M' | 'm' | 'w' | 'W' | '@' | '%' | '&' | '…' | '—' | 'Œ' | 'œ' => 1.05,
            'A'..='Z' | 'Ä' | 'Ö' | 'Ü' => 0.81,
            'a'..='z' | '0'..='9' | 'ä' | 'ö' | 'ü' | 'ß' => 0.63,
            _ => 1.0,
        };
        if w + dw > units {
            v.push(std::mem::take(&mut line));
            w = 0.
        }
        line.push(c);
        w += dw
    }
    if !line.is_empty() {
        v.push(line)
    }
    v
}
#[derive(Default)]
struct Page(String);
impl Page {
    fn bar(&mut self, x: i32, y: i32, w: i32, h: i32, color: &str) {
        let _ = writeln!(self.0, "{color} rg {x} {} {w} {h} re f", 842 - y - h);
    }
    fn text(&mut self, x: i32, y: i32, size: i32, bold: bool, col: &str, s: &str) -> Res<()> {
        let mut hex = String::new();
        for c in s.chars() {
            let _ = write!(hex, "{:02X}", ansi(c)?);
        }
        let _ = writeln!(
            self.0,
            "BT {col} rg /F{} {size} Tf {x} {} Td <{hex}> Tj ET",
            if bold { 2 } else { 1 },
            842 - y
        );
        Ok(())
    }
    fn base(from: Date, to: Date, when: Date) -> Res<Page> {
        let mut p = Page::default();
        p.bar(38, 33, 5, 25, GREEN);
        p.text(53, 53, 21, true, NAVY, "Arbeitszeitnachweis")?;
        p.text(385, 42, 10, true, NAVY, &format!("{from}  –  {to}"))?;
        p.text(385, 56, 9, false, GRAY, &format!("Erstellt am {when}"))?;
        p.bar(38, 71, 519, 1, RULE);
        Ok(p)
    }
    fn heading(&mut self, y: i32, summary: bool) -> Res<()> {
        self.bar(38, y, 519, 24, NAVY);
        for &(x, n) in if summary {
            &[
                (46, "Arbeitsplatz / Firma"),
                (234, "Einsätze"),
                (295, "Pause"),
                (356, "Anteil"),
                (418, "Strecke (km)"),
                (495, "Netto"),
            ][..]
        } else {
            &[
                (46, "Datum"),
                (116, "Arbeitsplatz / Firma"),
                (264, "Beginn"),
                (311, "Ende"),
                (365, "Pause"),
                (418, "Strecke (km)"),
                (495, "Netto"),
            ][..]
        } {
            self.text(x, y + 16, 9, true, WHITE, n)?
        }
        Ok(())
    }
}
pub fn report(b: &Book, ids: &[usize], from: Date, to: Date, when: Date) -> Res<String> {
    if ids.is_empty() {
        return Err("Keine Einträge im gewählten Zeitraum.".into());
    }
    if ids.len() > 10000 {
        return Err("Bitte für die PDF höchstens 10.000 Einsätze auswählen.".into());
    }
    let totals = b.totals(ids);
    let net: i32 = totals.iter().map(|t| t.1).sum();
    let pause: i32 = totals.iter().map(|t| t.2).sum();
    let mut pages = vec![];
    let mut p = Page::base(from, to, when)?;
    let mut y = 94;
    p.text(38, y, 9, true, GREEN, "ABSENDER")?;
    y += 18;
    let profile = b.profile.clone().unwrap_or_default();
    for (i, s) in profile.iter().enumerate() {
        if s.is_empty() {
            continue;
        }
        let s = match i {
            4 => format!("Tel. {s}"),
            5 => format!("E-Mail {s}"),
            _ => s.to_owned(),
        };
        for line in lines(&s, if i == 0 { 26.0 } else { 32.0 }) {
            p.text(38, y, if i == 0 { 12 } else { 10 }, i == 0, NAVY, &line)?;
            y += 14
        }
    }
    p.bar(384, 90, 173, 104, LIGHT);
    p.text(396, 108, 9, true, GREEN, "NETTOARBEITSZEIT")?;
    p.text(396, 135, 21, true, NAVY, &format!("{} Std.", hm(net)))?;
    p.text(396, 152, 9, false, NAVY, &format!("{} Einsätze", ids.len()))?;
    p.text(
        396,
        166,
        9,
        false,
        NAVY,
        &format!("Pause gesamt   {}", hm(pause)),
    )?;
    p.text(
        396,
        182,
        9,
        true,
        GREEN,
        &format!(
            "Strecke gesamt   {}",
            km_label(distance_total(totals.iter().map(|v| v.4)))
        ),
    )?;
    y = y.max(195) + 19;
    p.text(38, y, 13, true, NAVY, "Summe je Arbeitsplatz")?;
    y += 10;
    p.heading(y, true)?;
    y += 24;
    for &(id, t, pa, n, dist) in &totals {
        let names = lines(&b.places[&id], 19.0);
        let h = 12 + names.len() as i32 * 12;
        if y + h > 768 {
            pages.push(p);
            p = Page::base(from, to, when)?;
            p.heading(85, true)?;
            y = 109
        }
        for (i, s) in names.iter().enumerate() {
            p.text(46, y + 16 + i as i32 * 12, 9, true, NAVY, s)?
        }
        for (x, v) in [
            (234, n.to_string()),
            (295, hm(pa)),
            (
                356,
                format!("{:.1} %", 100. * t as f64 / net as f64).replace('.', ","),
            ),
            (418, dist.map(km).unwrap_or_else(|| "–".into())),
            (495, hm(t)),
        ] {
            p.text(
                x,
                y + 16,
                9,
                x == 495,
                if x == 495 { GREEN } else { NAVY },
                &v,
            )?
        }
        y += h;
        p.bar(38, y, 519, 1, RULE);
    }
    if y > 655 {
        pages.push(p);
        p = Page::base(from, to, when)?;
        y = 68
    }
    y += 30;
    p.text(38, y, 13, true, NAVY, "Einzelnachweis")?;
    y += 10;
    p.heading(y, false)?;
    y += 24;
    for &i in ids.iter().rev() {
        let r = &b.rows[i];
        let names = lines(&b.places[&r.id], 15.0);
        let note = lines(&r.note, 53.0);
        let h = 12 + 12 * (names.len() + note.len()) as i32;
        if y + h > 764 {
            pages.push(p);
            p = Page::base(from, to, when)?;
            p.heading(85, false)?;
            y = 109
        }
        for (x, v) in [
            (46, r.day.to_string()),
            (264, hm(r.start)),
            (311, r.finish()),
            (365, hm(r.pause)),
            (418, r.distance.map(km).unwrap_or_else(|| "–".into())),
            (495, hm(r.net())),
        ] {
            p.text(
                x,
                y + 16,
                9,
                x == 495,
                if x == 495 { GREEN } else { NAVY },
                &v,
            )?
        }
        y += 4;
        for s in &names {
            y += 12;
            p.text(116, y, 9, false, NAVY, s)?
        }
        for s in note {
            y += 12;
            p.text(116, y, 8, false, GRAY, &s)?
        }
        y += 8;
        p.bar(38, y, 519, 1, RULE);
    }
    if y < 705 {
        p.bar(38, y + 44, 203, 1, GRAY);
        p.bar(324, y + 44, 233, 1, GRAY);
        p.text(38, y + 58, 8, false, GRAY, "Ort, Datum")?;
        p.text(324, y + 58, 8, false, GRAY, "Unterschrift")?
    }
    pages.push(p);
    let count = pages.len();
    let kids = (0..count)
        .map(|i| format!("{} 0 R ", 5 + i * 2))
        .collect::<String>();
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        format!("<< /Type /Pages /Count {count} /Kids [{kids}] >>"),
    ];
    for f in ["Helvetica", "Helvetica-Bold"] {
        objects.push(format!(
            "<< /Type /Font /Subtype /Type1 /BaseFont /{f} /Encoding /WinAnsiEncoding >>"
        ))
    }
    for (i, mut p) in pages.into_iter().enumerate() {
        p.bar(38, 780, 519, 1, RULE);
        p.text(
            38,
            796,
            8,
            false,
            GRAY,
            "Stunden:Minuten   ·   +1 = Folgetag   ·   Startdatum zählt   ·   – = keine km-Angabe",
        )?;
        p.text(38, 810, 8, true, GREEN, "SaarOSS.de   /   Arbeitszeit")?;
        p.text(
            454,
            810,
            8,
            false,
            GRAY,
            &format!("Seite {} von {count}", i + 1),
        )?;
        objects.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {} 0 R >>",6+2*i));
        objects.push(format!(
            "<< /Length {} >>\nstream\n{}endstream",
            p.0.len(),
            p.0
        ))
    }
    let mut out = String::from("%PDF-1.4\n");
    let n = objects.len() + 1;
    let mut refs = format!("xref\n0 {n}\n0000000000 65535 f \n");
    for (i, obj) in objects.into_iter().enumerate() {
        let _ = writeln!(refs, "{:010} 00000 n ", out.len());
        let _ = writeln!(out, "{} 0 obj\n{obj}\nendobj", i + 1);
    }
    let pos = out.len();
    let _ = write!(
        out,
        "{refs}trailer\n<< /Size {n} /Root 1 0 R >>\nstartxref\n{pos}\n%%EOF\n"
    );
    Ok(out)
}
