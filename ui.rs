use super::*;
use Act::*;
impl App {
    fn hit(&mut self, a: Act, x: i32, y: i32, w: i32, h: i32, help: &str) {
        self.hits.push(Hit {
            i: a,
            x,
            y,
            w,
            h,
            tip: help.into(),
        })
    }
    fn hot(&self, a: Act) -> bool {
        self.hover == Some(a) || self.kbd == Some(a)
    }
    fn btn(
        &mut self,
        c: &mut Canvas,
        a: Act,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        icon: &str,
        label: &str,
        tip: &str,
        kind: u8,
    ) {
        let hot = self.hot(a);
        let (bg, fg) = match kind {
            1 => (if hot { 0x005e59 } else { TEAL }, WHITE),
            2 => (if hot { 0xc6efe8 } else { PALE }, TEAL),
            3 => (
                if hot { 0xffe6e5 } else { WHITE },
                if hot { 0xb03336 } else { MUT },
            ),
            _ => (if hot { 0xe7f0fb } else { WHITE }, INK),
        };
        if kind == 0 {
            c.rect(x, y, w, h, 8, if hot { TEAL } else { EDGE });
            c.rect(x + 1, y + 1, w - 2, h - 2, 7, bg)
        } else {
            c.rect(x, y, w, h, 8, bg)
        }
        if !icon.is_empty() {
            c.icon(
                if label.is_empty() { x + w / 2 } else { x + 20 },
                y + h / 2,
                16,
                fg,
                icon,
            )
        }
        if !label.is_empty() {
            let p = if icon.is_empty() { 0 } else { 21 };
            c.text(x + p + 3, y, w - p - 6, h, 14, fg, true, 1, label)
        }
        self.hit(a, x, y, w, h, tip)
    }
    fn card(&self, c: &Canvas, x: i32, y: i32, w: i32, h: i32) {
        c.rect(x, y + 2, w, h, 15, 0xe9eff5);
        c.rect(x, y, w, h, 15, EDGE);
        c.rect(x + 1, y + 1, w - 2, h - 2, 14, WHITE);
    }
    fn input(&mut self, c: &mut Canvas, i: usize, x: i32, y: i32, w: i32) {
        let icon = matches!(i, 0 | 1 | 7 | 8);
        let f = self.cal.is_none() && unsafe { GetFocus() } == self.ed[i];
        let p = if f { 2 } else { 1 };
        if i != 5 && i != 15 {
            c.text(x, y - 25, w, 22, 14, MUT, true, 0, LABEL[i]);
        }
        c.rect(x, y, w, 40, 8, if f { TEAL } else { 0xcbd8e4 });
        c.rect(x + p, y + p, w - 2 * p, 40 - 2 * p, 8 - p, WHITE);
        self.pos[i] = Some((x + 11, y + 9, w - if icon { 50 } else { 22 }, 23));
        self.hit(
            Field(i),
            x,
            y,
            w,
            40,
            match i {
                0 => "Neuen Namen eingeben oder rechts aus der Liste wählen",
                1 | 7 | 8 => "Datum eingeben oder mit dem Kalendersymbol auswählen",
                2 | 3 => {
                    "Uhrzeit als 08:15 oder 0815 eingeben. Ein früheres Ende zählt zum Folgetag."
                }
                4 => "Die Pause in ganzen Minuten wird automatisch abgezogen.",
                15 => "Gesamte Fahrtstrecke für diesen Einsatz, z. B. 12,5 km. Hin- und Rückweg zusammen eintragen.",
                5 => "Optionale Notiz zum Einsatz. Sie erscheint auch im PDF.",
                6 => "Namen eingeben, z. B. Werkstatt oder Firma Müller",
                _ => "Optionaler Absender für deinen PDF-Nachweis",
            },
        );
        if icon {
            let a = if i == 0 { Choose } else { Calendar(i) };
            if self.hot(a) {
                c.rect(x + w - 36, y + 4, 32, 32, 6, PALE)
            }
            c.icon(
                x + w - 20,
                y + 20,
                15,
                TEAL,
                if i == 0 { "\u{e70d}" } else { "\u{e787}" },
            );
            self.hit(
                a,
                x + w - 38,
                y,
                38,
                40,
                if i == 0 {
                    "Gespeicherten Arbeitsplatz auswählen"
                } else {
                    "Kalender öffnen"
                },
            )
        }
    }
    fn filter_btn(&mut self, c: &mut Canvas, x: i32, y: i32, w: i32) {
        let label = self
            .filter
            .and_then(|k| self.book.places.get(&k))
            .map_or("Alle Arbeitsplätze", |s| s.as_str());
        c.rect(x, y, w, 40, 8, if self.hot(Filter) { TEAL } else { EDGE });
        c.rect(x + 1, y + 1, w - 2, 38, 7, WHITE);
        c.icon(x + 21, y + 20, 15, TEAL, "\u{e71c}");
        c.text(x + 38, y, w - 75, 40, 14, INK, true, 0, label);
        c.icon(x + w - 20, y + 20, 13, MUT, "\u{e70d}");
        self.hit(
            Filter,
            x,
            y,
            w,
            40,
            "Einzelne Firma auswählen oder alle Arbeitsplätze anzeigen",
        )
    }
    fn pager(&mut self, c: &mut Canvas, x: i32, y: i32, w: i32, n: usize) {
        let count = n.div_ceil(self.per).max(1);
        c.rect(x + 18, y, w - 36, 1, 0, 0xedf1f5);
        let label = if n == 0 {
            "Keine Einträge".to_owned()
        } else {
            format!(
                "{} – {} von {}",
                self.page * self.per + 1,
                ((self.page + 1) * self.per).min(n),
                n
            )
        };
        c.text(x + 21, y, w - 140, 45, 13, MUT, false, 0, &label);
        if self.page > 0 {
            self.btn(
                c,
                Back,
                x + w - 92,
                y + 7,
                32,
                31,
                "\u{e76b}",
                "",
                "Vorherige Seite",
                0,
            )
        }
        if self.page + 1 < count {
            self.btn(
                c,
                More,
                x + w - 54,
                y + 7,
                32,
                31,
                "\u{e76c}",
                "",
                "Nächste Seite",
                0,
            )
        }
    }
    fn pages(&mut self, n: usize, p: i32) {
        self.per = p.max(1) as usize;
        self.page = self.page.min(n.saturating_sub(1) / self.per)
    }
    fn empty(&self, c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, title: &str, sub: &str) {
        let cy = y + h / 2;
        if h > 122 {
            c.rect(x + w / 2 - 23, cy - 53, 46, 46, 23, PALE);
            c.icon(x + w / 2, cy - 30, 22, TEAL, "\u{e9f9}")
        }
        c.text(x + 8, cy, w - 16, 24, 17, INK, true, 1, title);
        c.text(x + 8, cy + 25, w - 16, 23, 14, MUT, false, 1, sub);
    }
    fn profile_ui(&mut self, c: &mut Canvas, x: i32, w: i32) {
        self.card(c, x, 104, w, 451);
        c.rect(x + 26, 130, 48, 48, 14, PALE);
        c.icon(x + 50, 154, 23, TEAL, "\u{e77b}");
        c.text(
            x + 91,
            125,
            w - 124,
            30,
            20,
            INK,
            true,
            0,
            "Deine Angaben für den Arbeitszeitnachweis",
        );
        c.text(
            x + 91,
            156,
            w - 124,
            24,
            15,
            MUT,
            false,
            0,
            "Alle Felder sind freiwillig. Deine Angaben erscheinen als Absender auf der PDF.",
        );
        let fw = (w - 76) / 2;
        for i in 0..6 {
            self.input(
                c,
                9 + i,
                x + 26 + i as i32 % 2 * (fw + 24),
                221 + 85 * (i as i32 / 2),
                fw,
            )
        }
        c.rect(x + 26, 459, w - 52, 1, 0, EDGE);
        c.icon(x + 36, 504, 17, TEAL, "\u{e72e}");
        c.text(
            x + 55,
            484,
            w - 450,
            40,
            14,
            MUT,
            false,
            0,
            "Lokal auf deinem PC gespeichert",
        );
        if self.welcome {
            self.btn(
                c,
                Skip,
                x + w - 391,
                483,
                157,
                42,
                "",
                "Später eintragen",
                "Jetzt ohne Absender starten",
                0,
            )
        }
        self.btn(
            c,
            Profile,
            x + w - 219,
            483,
            193,
            42,
            "\u{e74e}",
            if self.welcome {
                "Speichern & starten"
            } else {
                "Profil speichern"
            },
            "Absender für zukünftige PDF-Nachweise speichern",
            1,
        );
        c.text(x+5,578,w-10,23,14,MUT,false,0,"Dein Profil kannst du jederzeit ändern. Bereits exportierte Nachweise bleiben unverändert.");
    }
    fn entry(&mut self, c: &mut Canvas, x: i32, w: i32) {
        self.card(c, x, 94, w, 205);
        c.icon(x + 33, 123, 20, TEAL, "\u{e823}");
        c.text(
            x + 53,
            104,
            w - 330,
            37,
            19,
            INK,
            true,
            0,
            if self.edit.is_some() {
                "Eintrag bearbeiten"
            } else {
                "Neuer Zeiteintrag"
            },
        );
        let net = if parse_km(&self.field(15)).is_err() {
            "Strecke prüfen".into()
        } else if let Ok(r) = self.row(1) {
            format!(
                "{}Netto   {} Std.",
                if r.end < r.start {
                    "Folgetag   ·   "
                } else {
                    ""
                },
                hm(r.net())
            )
        } else if !self.field(2).is_empty() && !self.field(3).is_empty() {
            "Zeiten prüfen".into()
        } else {
            "Netto   ––:–– Std.".into()
        };
        c.text(x + w - 288, 104, 264, 37, 16, TEAL, true, 2, &net);
        let nw = w - 44 - 146 - 2 * 103 - 105 - 4 * 13;
        self.input(c, 0, x + 22, 174, nw);
        let dx = x + 22 + nw + 13;
        self.input(c, 1, dx, 174, 146);
        self.input(c, 2, dx + 159, 174, 103);
        self.input(c, 3, dx + 275, 174, 103);
        self.input(c, 4, dx + 391, 174, 105);
        c.rect(x + 22, 239, 32, 32, 9, PALE);
        c.icon(x + 38, 255, 17, TEAL, "\u{e7ec}");
        c.text(x + 64, 235, 110, 40, 14, MUT, true, 0, LABEL[15]);
        self.input(c, 15, x + 172, 235, 118);
        self.input(c, 5, x + 303, 235, w - 573);
        self.btn(
            c,
            Cancel,
            x + w - 257,
            235,
            40,
            40,
            "\u{e711}",
            "",
            "Eingabe zurücksetzen oder Bearbeitung abbrechen",
            0,
        );
        self.btn(
            c,
            Entry,
            x + w - 205,
            235,
            183,
            40,
            if self.edit.is_some() {
                "\u{e74e}"
            } else {
                "\u{e710}"
            },
            if self.edit.is_some() {
                "Ändern"
            } else {
                "Zeit speichern"
            },
            "Arbeitszeit speichern und Übersicht aktualisieren",
            1,
        );
        self.btn(
            c,
            Prev,
            x,
            320,
            40,
            40,
            "\u{e76b}",
            "",
            "Einen Monat zurück",
            0,
        );
        c.text(x + 41, 320, 174, 40, 18, INK, true, 1, &self.month.title());
        self.btn(
            c,
            Next,
            x + 216,
            320,
            40,
            40,
            "\u{e76c}",
            "",
            "Einen Monat weiter",
            0,
        );
        self.btn(
            c,
            Now,
            x + 266,
            320,
            131,
            40,
            "",
            "Dieser Monat",
            "Aktuellen Monat anzeigen",
            0,
        );
        self.filter_btn(c, x + w - 255, 320, 255);
        let ids = self.selected();
        let totals = self.book.totals(&ids);
        let net: i32 = totals.iter().map(|t| t.1).sum();
        let y = 379;
        let h = c.h - 50 - y;
        let rw = (w * 30 / 100).clamp(258, 365);
        let lw = w - rw - 18;
        let rx = x + lw + 18;
        self.card(c, x, y, lw, h);
        self.card(c, rx, y, rw, h);
        c.text(x + 20, y + 7, lw - 40, 41, 18, INK, true, 0, "Zeiteinträge");
        c.text(
            x + 20,
            y + 7,
            lw - 40,
            41,
            14,
            MUT,
            false,
            2,
            &format!(
                "{} Einsätze   ·   Strecke {}",
                ids.len(),
                km_label(distance_total(totals.iter().map(|t| t.4)))
            ),
        );
        self.pages(ids.len(), (h - 100) / 59);
        if ids.is_empty() {
            self.empty(
                c,
                x,
                y + 32,
                lw,
                h - 42,
                "Keine Zeiten in dieser Ansicht",
                "Trage oben einen Einsatz ein oder ändere den Filter.",
            )
        } else {
            for (j, &i) in ids
                .iter()
                .skip(self.page * self.per)
                .take(self.per)
                .enumerate()
            {
                let r = &self.book.rows[i];
                let yy = y + 52 + 59 * j as i32;
                if self.hot(Edit(i)) || self.edit == Some(i) {
                    c.rect(x + 8, yy, lw - 16, 58, 8, 0xf1f9f8)
                }
                c.rect(x + 20, yy, lw - 40, 1, 0, 0xedf1f5);
                c.text(
                    x + 15,
                    yy + 7,
                    48,
                    24,
                    17,
                    INK,
                    true,
                    1,
                    &format!("{:02}", r.day.2),
                );
                c.text(
                    x + 15,
                    yy + 29,
                    48,
                    21,
                    13,
                    MUT,
                    false,
                    1,
                    &DAY[r.day.weekday()][..2],
                );
                c.rect(x + 74, yy + 14, 4, 32, 2, color(r.id));
                let name = &self.book.places[&r.id];
                c.text(x + 91, yy + 5, lw - 398, 25, 15, INK, true, 0, name);
                c.text(
                    x + 91,
                    yy + 29,
                    lw - 398,
                    22,
                    13,
                    MUT,
                    false,
                    0,
                    if r.note.is_empty() {
                        "Ohne Notiz"
                    } else {
                        &r.note
                    },
                );
                c.text(
                    x + lw - 300,
                    yy + 5,
                    130,
                    25,
                    14,
                    INK,
                    true,
                    0,
                    &format!("{} – {}", hm(r.start), r.finish()),
                );
                c.text(
                    x + lw - 300,
                    yy + 29,
                    130,
                    22,
                    13,
                    MUT,
                    false,
                    0,
                    &format!("{} Min. Pause", r.pause),
                );
                if let Some(value) = r.distance {
                    c.text(
                        x + lw - 184,
                        yy + 5,
                        80,
                        25,
                        17,
                        TEAL,
                        true,
                        2,
                        &hm(r.net()),
                    );
                    c.text(
                        x + lw - 189,
                        yy + 29,
                        85,
                        22,
                        13,
                        MUT,
                        false,
                        2,
                        &km_label(Some(value)),
                    );
                } else {
                    c.text(x + lw - 171, yy, 67, 58, 17, TEAL, true, 2, &hm(r.net()));
                }
                let help = format!("Bearbeiten   ·   {}   ·   {}", name, r.note);
                self.hit(Edit(i), x + 12, yy, lw - 62, 58, &help);
                self.btn(
                    c,
                    Edit(i),
                    x + lw - 89,
                    yy + 12,
                    34,
                    34,
                    "\u{e70f}",
                    "",
                    "Einsatz bearbeiten",
                    2,
                );
                self.btn(
                    c,
                    Delete(i),
                    x + lw - 49,
                    yy + 12,
                    34,
                    34,
                    "\u{e74d}",
                    "",
                    "Einsatz nach Rückfrage löschen",
                    3,
                );
            }
            self.pager(c, x, y + h - 47, lw, ids.len())
        }
        c.text(rx + 20, y + 8, rw - 40, 38, 18, INK, true, 0, "Arbeitszeit");
        let mid = rx + rw / 2;
        let cy = y + 110;
        c.arc(mid, cy, 51, 10, 0., 360., 0xe9eff6);
        let mut angle = -90.;
        for &(id, t, _, _, _) in &totals {
            let a = 360. * t as f32 / net as f32;
            c.arc(
                mid,
                cy,
                51,
                10,
                angle,
                if totals.len() > 1 {
                    (a - 2.).max(0.25)
                } else {
                    a
                },
                color(id),
            );
            angle += a
        }
        c.text(
            mid - 47,
            cy - 24,
            94,
            30,
            if net < 60000 { 21 } else { 16 },
            INK,
            true,
            1,
            &hm(net),
        );
        c.text(mid - 42, cy + 4, 84, 20, 12, MUT, true, 1, "Std : Min");
        let max = ((h - 221) / 29).max(0) as usize;
        let more = totals.len() > max;
        if totals.is_empty() {
            c.text(
                rx + 10,
                y + 168,
                rw - 20,
                28,
                14,
                MUT,
                false,
                1,
                "Noch keine Arbeitszeit",
            )
        }
        for (k, &(id, t, _, _, _)) in totals.iter().take(max).enumerate() {
            let yy = y + 173 + k as i32 * 29;
            c.rect(rx + 21, yy + 10, 9, 9, 5, color(id));
            c.text(
                rx + 39,
                yy,
                rw - 126,
                28,
                14,
                INK,
                false,
                0,
                &self.book.places[&id],
            );
            c.text(rx + rw - 86, yy, 65, 28, 14, INK, true, 2, &hm(t));
        }
        self.btn(
            c,
            Nav(2),
            rx + 16,
            y + h - 47,
            rw - 32,
            34,
            "\u{e9d2}",
            if more {
                "Alle in Auswertung"
            } else {
                "Zur Auswertung"
            },
            "Monat als PDF oder CSV auswerten",
            2,
        );
    }
    fn places(&mut self, c: &mut Canvas, x: i32, w: i32) {
        self.card(c, x, 98, w, 113);
        self.input(c, 6, x + 22, 147, w - 295);
        self.btn(
            c,
            Unname,
            x + w - 260,
            147,
            40,
            40,
            "\u{e711}",
            "",
            "Eingabe zurücksetzen",
            0,
        );
        self.btn(
            c,
            Add,
            x + w - 208,
            147,
            186,
            40,
            "\u{e74e}",
            if self.rename.is_some() {
                "Umbenennen"
            } else {
                "Hinzufügen"
            },
            "Namen speichern",
            1,
        );
        let n = self.book.places.len();
        let h = c.h - 282;
        self.card(c, x, 232, w, h);
        c.text(
            x + 24,
            242,
            w - 50,
            41,
            18,
            INK,
            true,
            0,
            &format!("Arbeitsplätze  ({n})"),
        );
        let totals: std::collections::BTreeMap<_, _> = self
            .book
            .totals(&(0..self.book.rows.len()).collect::<Vec<_>>())
            .into_iter()
            .map(|(i, t, _, n, d)| (i, (t, n, d)))
            .collect();
        self.pages(n, (h - 108) / 55);
        let mut list: Vec<_> = self
            .book
            .places
            .iter()
            .map(|(&id, n)| (id, n.clone()))
            .collect();
        list.sort_by_key(|(_, n)| n.to_lowercase());
        if n == 0 {
            self.empty(
                c,
                x,
                277,
                w,
                h - 66,
                "Hier ist Platz für deine Arbeitsplätze",
                "Beispiel: Firma Müller · Lager oder Arbeitsplatz 1",
            )
        }
        for (j, (id, name)) in list
            .into_iter()
            .skip(self.page * self.per)
            .take(self.per)
            .enumerate()
        {
            let yy = 288 + j as i32 * 55;
            let (t, num, dist) = totals.get(&id).copied().unwrap_or_default();
            c.rect(x + 22, yy, w - 44, 1, 0, EDGE);
            c.rect(x + 25, yy + 21, 12, 12, 6, color(id));
            c.text(x + 55, yy, w - 640, 55, 16, INK, true, 0, &name);
            c.text(x + w - 580, yy, 141, 55, 14, TEAL, true, 2, &km_label(dist));
            c.text(
                x + w - 427,
                yy,
                117,
                55,
                14,
                MUT,
                false,
                0,
                &format!("{num} Einsätze"),
            );
            c.text(
                x + w - 311,
                yy,
                101,
                55,
                16,
                TEAL,
                true,
                0,
                &format!("{} Std.", hm(t)),
            );
            self.btn(
                c,
                Rename(id),
                x + w - 203,
                yy + 10,
                130,
                35,
                "",
                "Umbenennen",
                "Namen für alle Einsätze ändern",
                0,
            );
            self.btn(
                c,
                Remove(id),
                x + w - 62,
                yy + 10,
                37,
                35,
                "\u{e74d}",
                "",
                "Nur unbenutzte Arbeitsplätze können entfernt werden",
                3,
            );
        }
        self.pager(c, x, 232 + h - 47, w, n)
    }

    fn stats(&mut self, c: &mut Canvas, x: i32, w: i32) {
        self.card(c, x, 98, w, 111);
        self.input(c, 7, x + 20, 145, 150);
        self.input(c, 8, x + 182, 145, 150);
        c.text(
            x + 344,
            120,
            w - 660,
            22,
            14,
            MUT,
            true,
            0,
            "Arbeitsplatz oder Firma",
        );
        self.filter_btn(c, x + 344, 145, w - 650);
        self.btn(
            c,
            All,
            x + w - 294,
            145,
            124,
            40,
            "",
            "Alle Daten",
            "Gesamten erfassten Zeitraum übernehmen",
            0,
        );
        self.btn(
            c,
            Apply,
            x + w - 158,
            145,
            138,
            40,
            "\u{e72c}",
            "Anzeigen",
            "Zeitraum anwenden",
            1,
        );
        let ids = self.selected();
        let list = self.book.totals(&ids);
        let net: i32 = list.iter().map(|t| t.1).sum();
        let br: i32 = list.iter().map(|t| t.2).sum();
        let fw = (w - 42) / 4;
        for (i, (icon, title, num)) in [
            ("\u{e823}", "Arbeitszeit netto", format!("{} Std.", hm(net))),
            (
                "\u{e7ec}",
                "Strecke",
                km_label(distance_total(list.iter().map(|v| v.4))),
            ),
            ("\u{e769}", "Pausen", format!("{} Std.", hm(br))),
            ("\u{e787}", "Einsätze", ids.len().to_string()),
        ]
        .iter()
        .enumerate()
        {
            let xx = x + i as i32 * (fw + 14);
            self.card(c, xx, 229, fw, 90);
            c.rect(xx + 15, 243, 29, 29, 9, PALE);
            c.icon(xx + 29, 257, 16, TEAL, icon);
            c.text(xx + 53, 243, fw - 61, 28, 14, MUT, true, 0, title);
            c.text(
                xx + 17,
                275,
                fw - 27,
                34,
                if num.len() > 12 { 17 } else { 22 },
                INK,
                true,
                0,
                num,
            )
        }
        let h = c.h - 391;
        self.card(c, x, 340, w, h);
        c.text(
            x + 22,
            349,
            w - 360,
            32,
            18,
            INK,
            true,
            0,
            &format!("{}  –  {}", self.from, self.to),
        );
        let pending =
            self.field(7) != self.from.to_string() || self.field(8) != self.to.to_string();
        c.text(
            x + 22,
            379,
            w - 337,
            24,
            14,
            if pending { 0xac5c16 } else { MUT },
            false,
            0,
            if pending {
                "Geänderten Zeitraum mit „Anzeigen“ übernehmen."
            } else {
                "Strecke, Zeitanteil und Nettozeit je Arbeitsplatz"
            },
        );
        self.btn(
            c,
            Csv,
            x + w - 313,
            356,
            102,
            40,
            "\u{e896}",
            "CSV",
            "Einzelnachweis als CSV für Tabellenprogramme speichern",
            0,
        );
        self.btn(
            c,
            Pdf,
            x + w - 199,
            356,
            178,
            40,
            "\u{e749}",
            "PDF & Drucken",
            "PDF mit Absender und Einzelzeiten speichern und zum Drucken öffnen",
            1,
        );
        let n = list.len();
        self.pages(n, (h - 125) / 57);
        if n == 0 {
            self.empty(
                c,
                x,
                408,
                w,
                h - 114,
                "Keine Einsätze gefunden",
                "Wähle einen anderen Zeitraum oder Arbeitsplatz.",
            )
        }
        for (j, &(id, t, _, cnt, dist)) in list
            .iter()
            .skip(self.page * self.per)
            .take(self.per)
            .enumerate()
        {
            let yy = 414 + j as i32 * 57;
            let pct = t as f32 / net as f32;
            let bw = w / 5;
            c.rect(x + 22, yy, w - 44, 1, 0, EDGE);
            c.rect(x + 23, yy + 22, 12, 12, 6, color(id));
            c.text(
                x + 49,
                yy,
                w - bw - 520,
                56,
                16,
                INK,
                true,
                0,
                &self.book.places[&id],
            );
            c.text(
                x + w - bw - 457,
                yy,
                107,
                56,
                14,
                MUT,
                false,
                0,
                &format!("{cnt} Einsätze"),
            );
            c.text(
                x + w - bw - 355,
                yy,
                123,
                56,
                14,
                TEAL,
                true,
                2,
                &km_label(dist),
            );
            c.rect(x + w - bw - 219, yy + 24, bw, 9, 5, 0xeaf0f6);
            c.rect(
                x + w - bw - 219,
                yy + 24,
                (bw as f32 * pct).round() as i32,
                9,
                5,
                color(id),
            );
            c.text(
                x + w - 208,
                yy,
                77,
                56,
                14,
                MUT,
                true,
                2,
                &format!("{:.1} %", pct * 100.).replace('.', ","),
            );
            c.text(
                x + w - 127,
                yy,
                105,
                56,
                17,
                TEAL,
                true,
                2,
                &format!("{} Std.", hm(t)),
            );
        }
        self.pager(c, x, 340 + h - 47, w, n)
    }
    fn safety(&mut self, c: &mut Canvas, x: i32, w: i32) {
        for (i, (a, ico, title, sub, button, tip)) in [
            (
                Backup,
                "\u{e74e}",
                "Sicherung erstellen",
                "Alle Zeiten, Arbeitsplätze und dein Profil in einer Datei speichern.",
                "Sichern",
                "Neue .saz-Datei speichern und prüfen",
            ),
            (
                Restore,
                "\u{e777}",
                "Daten wiederherstellen",
                "Eine Sicherungsdatei prüfen und nach Bestätigung übernehmen.",
                "Wiederherstellen",
                "Gespeicherte Daten einschließlich Profil ersetzen",
            ),
            (
                Folder,
                "\u{e8b7}",
                "Automatische Sicherungen",
                "Vor Änderungen werden bis zu 30 frühere Stände aufbewahrt.",
                "Ordner öffnen",
                "Lokalen Ordner mit Sicherungen öffnen",
            ),
        ]
        .iter()
        .enumerate()
        {
            let y = 103 + i as i32 * 131;
            self.card(c, x, y, w, 112);
            c.rect(x + 23, y + 30, 52, 52, 15, PALE);
            c.icon(x + 49, y + 56, 23, TEAL, ico);
            c.text(x + 94, y + 24, w - 306, 30, 18, INK, true, 0, title);
            c.text(x + 94, y + 55, w - 304, 27, 14, MUT, false, 0, sub);
            self.btn(
                c,
                *a,
                x + w - 191,
                y + 35,
                167,
                42,
                "",
                button,
                tip,
                if i == 0 { 1 } else { 0 },
            )
        }
        c.text(x + 6, 508, w - 12, 31, 16, INK, true, 0, "Datenschutz");
        c.text(x+6,545,w-12,25,14,MUT,false,0,"Zeiten und Profil bleiben lokal. Dateien und Sicherungen sind unverschlüsselt. Bewahre sie geschützt auf.");
        c.text(x+6,573,w-12,25,14,MUT,false,0,"Sichere deine Daten regelmäßig auf einem zweiten Laufwerk. Bei der Deinstallation bleiben die Daten erhalten.");
        c.text(
            x + 6,
            608,
            w - 12,
            25,
            14,
            TEAL,
            true,
            0,
            &self.store.file().display().to_string(),
        );
    }
    fn calendar(&mut self, c: &mut Canvas, i: usize, d: Date) {
        self.hits.clear();
        self.pos.fill(None);
        let (x, y, w) = ((c.w + 203) / 2 - 195, 143, 390);
        c.rect(x - 6, y - 5, w + 12, 407, 20, 0xc8d7e4);
        self.card(c, x, y, w, 398);
        c.text(
            x + 20,
            y + 10,
            290,
            35,
            16,
            MUT,
            true,
            0,
            &format!("{} auswählen", LABEL[i]),
        );
        self.btn(
            c,
            Dismiss,
            x + w - 53,
            y + 10,
            34,
            32,
            "\u{e711}",
            "",
            "Schließen",
            0,
        );
        self.btn(
            c,
            PrevCal,
            x + 20,
            y + 53,
            37,
            35,
            "\u{e76b}",
            "",
            "Voriger Monat",
            0,
        );
        self.btn(
            c,
            NextCal,
            x + w - 57,
            y + 53,
            37,
            35,
            "\u{e76c}",
            "",
            "Nächster Monat",
            0,
        );
        c.text(x + 57, y + 53, w - 114, 35, 17, INK, true, 1, &d.title());
        for k in 0..7 {
            c.text(
                x + 20 + 50 * k,
                y + 96,
                50,
                27,
                14,
                MUT,
                true,
                1,
                &DAY[k as usize][..2],
            );
        }
        for k in 1..=d.days() {
            let j = k - 1 + d.weekday() as i32;
            let dt = Date(d.0, d.1, k);
            self.btn(
                c,
                Pick(k),
                x + 22 + 50 * (j % 7),
                y + 126 + 43 * (j / 7),
                46,
                38,
                "",
                &k.to_string(),
                &dt.to_string(),
                if self.field(i) == dt.to_string() {
                    1
                } else if dt == today() {
                    2
                } else {
                    0
                },
            )
        }
    }
    pub(super) fn draw(&mut self, c: &mut Canvas) {
        self.s = c.s;
        self.hits.clear();
        self.pos.fill(None);
        c.rect(0, 0, c.w + 2, c.h + 2, 0, BG);
        c.rect(0, 0, 205, c.h + 2, 0, DARK);
        c.app_icon(13, 19, 56);
        c.text(75, 21, 121, 32, 22, WHITE, true, 0, "SaarOSS");
        c.text(76, 51, 121, 21, 14, 0xb6cbdc, false, 0, "Arbeitszeit");
        c.rect(20, 94, 165, 1, 0, 0x263e57);
        c.text(24, 111, 160, 29, 12, 0x9db5cb, true, 0, "ARBEITSBEREICH");
        for (i, &(ico, t, help)) in TABS.iter().enumerate() {
            let y = 150 + 53 * i as i32;
            let active = self.tab == i;
            if active || self.hot(Nav(i)) {
                c.rect(13, y, 179, 45, 10, if active { 0x1e464f } else { 0x1c344f });
            }
            let col = if active {
                MINT
            } else if self.welcome {
                0x849caf
            } else {
                0xcbd9e7
            };
            c.icon(37, y + 22, 18, col, ico);
            c.text(
                58,
                y,
                132,
                45,
                15,
                if active { WHITE } else { col },
                true,
                0,
                t,
            );
            if !self.welcome {
                self.hit(Nav(i), 13, y, 179, 45, help)
            }
        }
        let h = c.h;
        c.rect(19, h - 147, 168, 1, 0, 0x2a4057);
        c.icon(33, h - 118, 16, MINT, "\u{e72e}");
        c.text(
            52,
            h - 133,
            140,
            30,
            14,
            WHITE,
            true,
            0,
            "Lokal gespeichert",
        );
        c.text(22, h - 96, 170, 24, 14, 0xc1d4e4, false, 0, "SaarOSS.de");
        c.text(
            22,
            h - 74,
            170,
            22,
            13,
            0x9fb6cb,
            false,
            0,
            "Michael Nicola",
        );
        c.text(
            22,
            h - 43,
            170,
            27,
            13,
            if self.hot(Info) { WHITE } else { MINT },
            true,
            0,
            "Über die App   ·   1.1.1",
        );
        self.hit(
            Info,
            17,
            h - 49,
            177,
            38,
            "Hersteller, ChatGPT (OpenAI), Lizenz und Tastenkürzel",
        );
        let w = (c.w - 261).min(1490);
        let x = (c.w + 205 - w) / 2;
        c.text(
            x,
            22,
            w - 302,
            49,
            29,
            INK,
            true,
            0,
            if self.welcome {
                "Willkommen bei SaarOSS Arbeitszeit"
            } else {
                TABS[self.tab].1
            },
        );
        let d = today();
        c.text(
            x + w - 270,
            24,
            270,
            43,
            15,
            MUT,
            true,
            2,
            &format!(
                "{}, {}. {} {}",
                DAY[d.weekday()],
                d.2,
                MONTH[d.1 as usize - 1],
                d.0
            ),
        );
        match self.tab {
            0 => self.entry(c, x, w),
            1 => self.places(c, x, w),
            2 => self.stats(c, x, w),
            3 => self.profile_ui(c, x, w),
            _ => self.safety(c, x, w),
        }
        if let Some((i, d)) = self.cal {
            self.calendar(c, i, d)
        }
        let help = self
            .hover
            .or(self.kbd)
            .and_then(|a| self.hits.iter().find(|h| h.i == a))
            .map(|h| h.tip.as_str())
            .unwrap_or("Mit der Maus über eine Funktion fahren, um Hilfe zu erhalten.");
        let text = if self.status.is_empty() || self.hover.is_some() {
            help
        } else {
            &self.status
        };
        c.icon(x + 9, h - 24, 14, TEAL, "\u{e946}");
        c.text(
            x + 26,
            h - 40,
            w - 26,
            33,
            13,
            if self.status.is_empty() { MUT } else { TEAL },
            false,
            0,
            text,
        );
    }
}
