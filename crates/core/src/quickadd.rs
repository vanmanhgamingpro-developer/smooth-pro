//! "Dentist tomorrow 3pm" / "Dentysta jutro 15:30" / "Khám răng ngày mai 15:30" → a title, a day and maybe a time.
use crate::date::Date;

/// Normalize full-width digits and mathematical operators for search.
pub(crate) fn narrow(text: &str) -> String {
    let one = |c: char| match c {
        '\u{ff01}'..='\u{ff5e}' => char::from_u32(c as u32 - 0xfee0).unwrap_or(c),
        '\u{3000}' => ' ',
        '\u{660}'..='\u{669}' | '\u{6f0}'..='\u{6f9}' => (b'0' + (c as u32 & 15) as u8) as char,
        '\u{66b}' => '.',
        '،' => ',',
        '؛' => ';',
        c => c,
    };
    text.chars().map(one).collect()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub title: String,
    pub day: Date,
    /// Minutes after midnight. `None` means a thing to do, not an appointment.
    pub minutes: Option<i64>,
}

const DAYS: [&[&str]; 7] = [
    &["monday", "mon", "poniedziałek", "poniedzialek", "pon"],
    &["tuesday", "tue", "wtorek", "wt"],
    &["wednesday", "wed", "środa", "środę", "sroda", "srode", "śr"],
    &["thursday", "thu", "czwartek", "czw"],
    &["friday", "fri", "piątek", "piatek", "pt"],
    &["saturday", "sat", "sobota", "sobotę", "sobote", "sob"],
    &["sunday", "sun", "niedziela", "niedzielę", "niedziele", "nd"],
];

fn next_weekday(today: Date, weekday: usize) -> Date {
    let ahead = (weekday as i64 - today.weekday() as i64).rem_euclid(7);
    today.add(if ahead == 0 { 7 } else { ahead })
}

/// Vietnamese dates take two words. Read them before "thu" can match Thursday
/// and leave names like Mai on their own in the title.
fn vietnamese_day(first: &str, second: &str, today: Date) -> Option<Date> {
    let second = second.trim_matches([',', ';']).to_lowercase();
    let weekday = match (first, second.as_str()) {
        ("hôm" | "hom", "nay") => return Some(today),
        ("ngày" | "ngay", "mai") => return Some(today.add(1)),
        ("ngày" | "ngay", "kia") => return Some(today.add(2)),
        ("thứ" | "thu", "hai" | "2") => 0,
        ("thứ" | "thu", "ba" | "3") => 1,
        ("thứ" | "thu", "tư" | "tu" | "4") => 2,
        ("thứ" | "thu", "năm" | "nam" | "5") => 3,
        ("thứ" | "thu", "sáu" | "sau" | "6") => 4,
        ("thứ" | "thu", "bảy" | "bay" | "7") => 5,
        ("chủ" | "chu", "nhật" | "nhat") => 6,
        _ => return None,
    };
    Some(next_weekday(today, weekday))
}

fn time(tok: &str) -> Option<i64> {
    let t = tok.to_lowercase();
    let (body, pm) = if let Some(b) = t.strip_suffix("pm") {
        (b.to_string(), Some(true))
    } else if let Some(b) = t.strip_suffix("am") {
        (b.to_string(), Some(false))
    } else {
        (t, None)
    };
    let (h, m) = match body.split_once([':', '.', 'h']) {
        Some((h, "")) if pm.is_none() && body.ends_with('h') => (h.parse().ok()?, 0),
        Some((h, m)) if m.len() == 2 => (h.parse::<i64>().ok()?, m.parse::<i64>().ok()?),
        Some(_) => return None,
        None if pm.is_some() => (body.parse().ok()?, 0),
        None => return None,
    };
    let h = match pm {
        Some(p) if (1..=12).contains(&h) => h % 12 + if p { 12 } else { 0 },
        Some(_) => return None,
        None => h,
    };
    ((0..24).contains(&h) && (0..60).contains(&m)).then(|| h * 60 + m)
}

pub fn parse(text: &str, today: Date) -> Option<Entry> {
    let mut day = today;
    let mut minutes = None;
    let mut words: Vec<&str> = Vec::new();
    let toks: Vec<&str> = text.split_whitespace().collect();
    let mut i = 0;
    while i < toks.len() {
        let raw = toks[i];
        let low = raw.trim_matches([',', ';']).to_lowercase();
        i += 1;
        if minutes.is_none() {
            // "3 pm"
            if let Some(next) = toks.get(i).map(|t| t.to_lowercase()).filter(|t| t == "pm" || t == "am") {
                if let Some(m) = time(&format!("{low}{next}")) {
                    minutes = Some(m);
                    i += 1;
                    drop_joiner(&mut words);
                    continue;
                }
            }
            if let Some(m) = time(&low) {
                minutes = Some(m);
                drop_joiner(&mut words);
                continue;
            }
        }
        if day == today {
            let hit = match low.as_str() {
                "today" | "dzisiaj" | "dziś" | "dzis" => Some(today),
                "tomorrow" | "jutro" => Some(today.add(1)),
                "pojutrze" => Some(today.add(2)),
                _ => {
                    let pair = toks.get(i).and_then(|next| vietnamese_day(&low, next, today));
                    if pair.is_some() {
                        i += 1;
                    }
                    pair.or_else(|| DAYS.iter().position(|n| n.contains(&low.as_str())).map(|wd| next_weekday(today, wd)))
                }
            };
            if let Some(d) = hit {
                day = d;
                drop_joiner(&mut words);
                continue;
            }
        }
        words.push(raw);
    }
    let title = words.join(" ").trim_matches([',', ' ']).to_string();
    (!title.is_empty()).then_some(Entry { title, day, minutes })
}

fn drop_joiner(words: &mut Vec<&str>) {
    if words.last().is_some_and(|w| ["at", "on", "o", "w", "we", "na", "lúc", "luc", "vào", "vao", "@"].contains(&w.to_lowercase().as_str())) {
        words.pop();
    }
}

/// `25`, `10m`, `1h 30m`, `90s`, `1:30` → seconds.
pub fn duration(text: &str) -> Option<i64> {
    let t = text.trim().to_lowercase();
    if let Ok(m) = t.parse::<i64>() {
        return (1..=1440).contains(&m).then(|| m * 60);
    }
    if let Some((m, s)) = t.split_once(':') {
        let v = m.trim().parse::<i64>().ok()?.checked_mul(60)?.checked_add(s.trim().parse().ok()?)?;
        return (v > 0 && v <= DAY_MAX).then_some(v);
    }
    let (mut total, mut num) = (0i64, String::new());
    let mut unit = String::new();
    let mut flush = |num: &mut String, unit: &mut String| -> Option<()> {
        if num.is_empty() && unit.is_empty() {
            return Some(());
        }
        let k = match unit.as_str() {
            "h" | "hr" | "hour" | "hours" | "godz" | "g" | "giờ" | "gio" | "tiếng" | "tieng" => 3600,
            "m" | "min" | "mins" | "minutes" | "minut" | "phút" | "phut" => 60,
            "s" | "sec" | "secs" | "sek" | "giây" | "giay" => 1,
            _ => return None,
        };
        let secs = (num.replace(',', ".").parse::<f64>().ok()? * k as f64).round();
        if !(0.0..=DAY_MAX as f64).contains(&secs) {
            return None;
        }
        total = total.checked_add(secs as i64)?;
        num.clear();
        unit.clear();
        Some(())
    };
    for c in t.chars() {
        if c.is_ascii_digit() {
            if !unit.is_empty() {
                flush(&mut num, &mut unit)?;
            }
            num.push(c);
        } else if matches!(c, '.' | ',') && !num.is_empty() && unit.is_empty() {
            // "1.5h", or "2,5 min" the way it is written in Polish.
            num.push(c);
        } else if c.is_alphabetic() {
            unit.push(c);
        }
    }
    flush(&mut num, &mut unit)?;
    (total > 0 && total <= DAY_MAX).then_some(total)
}
const DAY_MAX: i64 = 86_400;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn understands() {
        let t = Date::new(2026, 12, 24); // Thursday
        let p = |s: &str| parse(s, t).map(|e| (e.title, e.day, e.minutes));
        assert_eq!(p("Dentist 3pm"), Some(("Dentist".into(), t, Some(900))));
        assert_eq!(p("Dentist at 3 pm tomorrow"), Some(("Dentist".into(), t.add(1), Some(900))));
        assert_eq!(p("Dentysta jutro o 15:30"), Some(("Dentysta".into(), t.add(1), Some(930))));
        assert_eq!(p("Call Sam on Friday"), Some(("Call Sam".into(), t.add(1), None)));
        assert_eq!(p("Obiad w czwartek 12.00"), Some(("Obiad".into(), t.add(7), Some(720))));
        assert_eq!(p("Buy 2 tickets"), Some(("Buy 2 tickets".into(), t, None)));
        assert_eq!(p("15:00"), None);
        assert_eq!(time("9223372036854775807h"), None);
        assert_eq!(time("9223372036854775807:30"), None);
        assert_eq!(p("  "), None);
    }
    #[test]
    fn vietnamese_calendar_entries() {
        let today = Date::new(2026, 12, 24);
        for (text, title, days, minutes) in [
            ("Hôm nay, ăn trưa 13:00", "ăn trưa", 0, Some(780)),
            ("Gặp Mai ngày mai lúc 9h30", "Gặp Mai", 1, Some(570)),
            ("Hop thu 2 luc 08:00", "Hop", 4, Some(480)),
            ("Gọi về nhà 20h", "Gọi về nhà", 0, Some(1200)),
            ("Đi chợ vào chủ nhật", "Đi chợ", 3, None),
        ] {
            assert_eq!(parse(text, today), Some(Entry { title: title.into(), day: today.add(days), minutes }));
        }
    }
    #[test]
    fn durations() {
        assert_eq!(duration("1 giờ 5 phút 3 giây"), Some(3903));
        assert_eq!(duration("25 phut"), Some(1500));
        for (s, v) in [
            ("25", 1500),
            ("10m", 600),
            ("1h 30m", 5400),
            ("1h30", 0),
            ("90s", 90),
            ("1:30", 90),
            ("5 min", 300),
            ("0", 0),
            ("abc", 0),
            ("99999999999999999999h", 0),
            ("1.5h", 5400),
            ("2,5 min", 150),
            ("0.5 h 10m", 2400),
            ("1..5h", 0),
            ("1.5", 0),
        ] {
            assert_eq!(duration(s).unwrap_or(0), v, "{s}");
        }
    }
}
