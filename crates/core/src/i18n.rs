//! English is the source language; the key is the English text itself.
use crate::config::Lang;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

static LANGUAGE: AtomicU8 = AtomicU8::new(Lang::En as u8);

pub fn set_language(lang: Lang) {
    LANGUAGE.store(lang as u8, Ordering::Relaxed);
}

pub fn language_code() -> &'static str {
    match language() {
        Lang::Vi => "vi",
        Lang::Pl => "pl",
        _ => "en",
    }
}
pub fn language() -> Lang {
    Lang::ALL[LANGUAGE.load(Ordering::Relaxed) as usize]
}

pub fn decimal_comma() -> bool {
    matches!(language(), Lang::Pl | Lang::Vi)
}

type Table = HashMap<&'static str, &'static str>;

fn table(lang: Lang) -> &'static Table {
    static PL: OnceLock<Table> = OnceLock::new();
    static VI: OnceLock<Table> = OnceLock::new();
    let (cache, entries) = match lang {
        Lang::Pl => (&PL, include_str!("pl.txt")),
        Lang::Vi => (&VI, include_str!("vi.txt")),
        _ => unreachable!("English is the source text"),
    };
    cache.get_or_init(|| entries.lines().filter_map(|l| l.split_once(" = ")).collect())
}

pub fn tr(en: &'static str) -> &'static str {
    match language() {
        lang @ (Lang::Pl | Lang::Vi) => table(lang).get(en).copied().unwrap_or(en),
        _ => en,
    }
}

pub fn known(en: &str) -> bool {
    [Lang::Pl, Lang::Vi].iter().all(|&lang| table(lang).contains_key(en))
}

/// `n` of something, with Polish plural forms: `plural(5, "app", "apps", ["aplikacja", "aplikacje", "aplikacji"])`.
pub fn plural(n: u64, one: &str, many: &str, pl: [&str; 3]) -> String {
    let word = match language() {
        Lang::Pl => match (n, n % 10, n % 100) {
            (1, ..) => pl[0],
            (_, 2..=4, t) if !(12..=14).contains(&t) => pl[1],
            _ => pl[2],
        },
        Lang::Vi => table(Lang::Vi).get(one).copied().unwrap_or(one),
        _ if n == 1 => one,
        _ => many,
    };
    format!("{n} {word}")
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const MONTHS_PL: [&str; 12] = ["stycznia", "lutego", "marca", "kwietnia", "maja", "czerwca", "lipca", "sierpnia", "września", "października", "listopada", "grudnia"];
const MONTHS_PL_NOM: [&str; 12] = ["Styczeń", "Luty", "Marzec", "Kwiecień", "Maj", "Czerwiec", "Lipiec", "Sierpień", "Wrzesień", "Październik", "Listopad", "Grudzień"];
const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const DAYS_PL: [&str; 7] = ["poniedziałek", "wtorek", "środa", "czwartek", "piątek", "sobota", "niedziela"];
const SHORT_PL: [&str; 7] = ["pon.", "wt.", "śr.", "czw.", "pt.", "sob.", "niedz."];

const MONTHS_VI: [&str; 12] = ["Tháng 1", "Tháng 2", "Tháng 3", "Tháng 4", "Tháng 5", "Tháng 6", "Tháng 7", "Tháng 8", "Tháng 9", "Tháng 10", "Tháng 11", "Tháng 12"];
const DAYS_VI: [&str; 7] = ["Thứ hai", "Thứ ba", "Thứ tư", "Thứ năm", "Thứ sáu", "Thứ bảy", "Chủ nhật"];
const SHORT_VI: [&str; 7] = ["T2", "T3", "T4", "T5", "T6", "T7", "CN"];

pub fn weekday(w: usize) -> &'static str {
    match language() {
        Lang::Pl => DAYS_PL[w % 7],
        Lang::Vi => DAYS_VI[w % 7],
        _ => DAYS[w % 7],
    }
}
pub fn weekday_short(w: usize) -> &'static str {
    match language() {
        Lang::Pl => SHORT_PL[w % 7],
        Lang::Vi => SHORT_VI[w % 7],
        _ => &DAYS[w % 7][..3],
    }
}
pub fn month(m: u8) -> &'static str {
    let i = (m.max(1) as usize - 1) % 12;
    match language() {
        Lang::Pl => MONTHS_PL_NOM[i],
        Lang::Vi => MONTHS_VI[i],
        _ => MONTHS[i],
    }
}
/// Polish names of days are written small, but not at the beginning of a line.
pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
/// `Thursday, December 24` / `czwartek, 24 grudnia`.
pub fn long_date(d: crate::date::Date) -> String {
    let i = (d.m.max(1) as usize - 1) % 12;
    match language() {
        Lang::Pl => format!("{}, {} {}", weekday(d.weekday()), d.d, MONTHS_PL[i]),
        Lang::Vi => format!("{}, {} tháng {}", weekday(d.weekday()), d.d, i + 1),
        _ => format!("{}, {} {}", weekday(d.weekday()), MONTHS[i], d.d),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_translation_keeps_its_placeholders() {
        for (lang, text) in [(Lang::Pl, include_str!("pl.txt")), (Lang::Vi, include_str!("vi.txt"))] {
            let t = table(lang);
            assert_eq!(t.len(), text.lines().filter(|line| line.contains(" = ")).count());
            for (&key, &translation) in t {
                assert!(!translation.trim().is_empty(), "{lang:?} {key}");
                assert_eq!(key.matches("{}").count(), translation.matches("{}").count(), "{lang:?} {key}");
            }
        }
    }
    #[test]
    fn plurals_and_dates() {
        let p = ["plik", "pliki", "plików"];
        let f = |n| plural(n, "file", "files", p);
        assert_eq!((f(1), f(2)), ("1 file".into(), "2 files".into()));
        set_language(Lang::Pl);
        assert_eq!((0..7).map(|d| capital(weekday(d))).collect::<String>(), "PoniedziałekWtorekŚrodaCzwartekPiątekSobotaNiedziela");
        assert_eq!([f(1), f(3), f(5), f(12), f(22)], ["1 plik", "3 pliki", "5 plików", "12 plików", "22 pliki"].map(String::from));
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "czwartek, 24 grudnia");
        set_language(Lang::Vi);
        assert_eq!((f(1), f(12)), ("1 tệp".into(), "12 tệp".into()));
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "Thứ năm, 24 tháng 12");
        assert_eq!((weekday_short(6), month(12), tr("Good morning")), ("CN", "Tháng 12", "Chào buổi sáng"));
        set_language(Lang::En);
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "Thursday, December 24");
    }
}
