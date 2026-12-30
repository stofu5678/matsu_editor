//! The date and the time that `F_INS_DATE` and `F_INS_TIME` insert, and the clock they read.
//!
//! Sakura formats with the Windows API `GetDateFormat` / `GetTimeFormat`
//! (`CFormatManager::MyGetDateFormat`, `MyGetTimeFormat` in `sakura_core/env/CFormatManager.cpp`)
//! and a *picture* string such as `yyyy'年'M'月'd'日('dddd')'`. This module implements the
//! pictures. The names of the weekdays, the months and the half days are the ones of the language of
//! the program: Sakura asks Windows for the names in the language of its texts
//! (`CSelectLang::getDefaultLangId()`, lines 55 and 89 of that file).
//!
//! Supported letters. Date: `d dd ddd dddd` (day, weekday), `M MM MMM MMMM` (month), `y yy yyyy`
//! (year). Time: `h hh` (12-hour clock), `H HH`, `m mm`, `s ss`, `t tt` (午前 / 午後, AM / PM). Text between
//! single quotes is copied (`''` is a quote); any other char is copied. The letters of the
//! other kind, and the era `g`, are copied like any other char.

use chrono::{Datelike, Timelike};
use matsu_i18n::{Key, Language, key};

/// Sakura's default date picture (`m_szDateFormat`, `CShareData::InitShareData`, and
/// `STR_DATA_FORMAT` in `sakura_core/sakura_rc.rc`). Each language has its own.
pub const DEFAULT_DATE_PICTURE: Key = key!("defaults-date-format");

/// Sakura's default time picture (`m_szTimeFormat`, `STR_TIME_FORMAT`).
pub const DEFAULT_TIME_PICTURE: Key = key!("defaults-time-format");

/// A date and a time of day on a wall clock, without a time zone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalTime {
    pub year: i32,
    /// 1-12.
    pub month: u32,
    /// 1-31.
    pub day: u32,
    /// 0 is Sunday.
    pub weekday: u32,
    /// 0-23.
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

/// Where the commands get the time from. The commands use [`SystemClock`]; tests give their own.
pub trait Clock {
    /// The current local time (Sakura: `GetLocalTime`).
    fn now(&self) -> LocalTime;
}

/// The clock of the computer, in the time zone of the computer.
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> LocalTime {
        let t = chrono::Local::now();
        LocalTime {
            year: t.year(),
            month: t.month(),
            day: t.day(),
            weekday: t.weekday().num_days_from_sunday(),
            hour: t.hour(),
            minute: t.minute(),
            second: t.second(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Date,
    Time,
}

/// The date by a picture like `GetDateFormat`'s (see the [module documentation](self)).
pub fn format_date(t: &LocalTime, picture: &str) -> String {
    format_picture(t, picture, Kind::Date, matsu_i18n::language())
}

/// The time of day by a picture like `GetTimeFormat`'s.
pub fn format_time(t: &LocalTime, picture: &str) -> String {
    format_picture(t, picture, Kind::Time, matsu_i18n::language())
}

/// `dddd`, from Sunday on.
const WEEKDAYS: [Key; 7] = [
    key!("defaults-weekday-sunday"),
    key!("defaults-weekday-monday"),
    key!("defaults-weekday-tuesday"),
    key!("defaults-weekday-wednesday"),
    key!("defaults-weekday-thursday"),
    key!("defaults-weekday-friday"),
    key!("defaults-weekday-saturday"),
];
/// `ddd`.
const SHORT_WEEKDAYS: [Key; 7] = [
    key!("defaults-weekday-short-sunday"),
    key!("defaults-weekday-short-monday"),
    key!("defaults-weekday-short-tuesday"),
    key!("defaults-weekday-short-wednesday"),
    key!("defaults-weekday-short-thursday"),
    key!("defaults-weekday-short-friday"),
    key!("defaults-weekday-short-saturday"),
];
/// `MMMM`.
const MONTHS: [Key; 12] = [
    key!("defaults-month-january"),
    key!("defaults-month-february"),
    key!("defaults-month-march"),
    key!("defaults-month-april"),
    key!("defaults-month-may"),
    key!("defaults-month-june"),
    key!("defaults-month-july"),
    key!("defaults-month-august"),
    key!("defaults-month-september"),
    key!("defaults-month-october"),
    key!("defaults-month-november"),
    key!("defaults-month-december"),
];
/// `MMM`.
const SHORT_MONTHS: [Key; 12] = [
    key!("defaults-month-short-january"),
    key!("defaults-month-short-february"),
    key!("defaults-month-short-march"),
    key!("defaults-month-short-april"),
    key!("defaults-month-short-may"),
    key!("defaults-month-short-june"),
    key!("defaults-month-short-july"),
    key!("defaults-month-short-august"),
    key!("defaults-month-short-september"),
    key!("defaults-month-short-october"),
    key!("defaults-month-short-november"),
    key!("defaults-month-short-december"),
];

fn format_picture(t: &LocalTime, picture: &str, kind: Kind, language: Language) -> String {
    let chars: Vec<char> = picture.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\'' && chars.get(i + 1) == Some(&'\'') {
            // two quotes outside quoted text are one quote
            out.push('\'');
            i += 2;
            continue;
        }
        if c == '\'' {
            // quoted text up to the closing quote; two quotes in it are one quote
            i += 1;
            while i < chars.len() {
                if chars[i] == '\'' {
                    if chars.get(i + 1) == Some(&'\'') {
                        out.push('\'');
                        i += 2;
                        continue;
                    }
                    i += 1;
                    break;
                }
                out.push(chars[i]);
                i += 1;
            }
            continue;
        }
        let run = chars[i..].iter().take_while(|&&x| x == c).count();
        i += run;
        match field(t, kind, c, run, language) {
            Some(text) => out.push_str(&text),
            None => out.extend(std::iter::repeat_n(c, run)),
        }
    }
    out
}

/// The text of the field made of `run` times the letter `c`, or `None` if it is not a field.
fn field(t: &LocalTime, kind: Kind, c: char, run: usize, language: Language) -> Option<String> {
    // the name of the day or the month, counted from 0
    let name = |names: &[Key], number: u32| {
        let name = names[number as usize % names.len()];
        name.text_for(language).to_owned()
    };
    let hour12 = if t.hour.is_multiple_of(12) {
        12
    } else {
        t.hour % 12
    };
    // two digits when the letter is doubled
    let n = |value: u32| {
        if run >= 2 {
            format!("{value:02}")
        } else {
            value.to_string()
        }
    };
    Some(match (kind, c) {
        (Kind::Date, 'd') => match run {
            1 | 2 => n(t.day),
            3 => name(&SHORT_WEEKDAYS, t.weekday),
            _ => name(&WEEKDAYS, t.weekday),
        },
        (Kind::Date, 'M') => match run {
            1 | 2 => n(t.month),
            3 => name(&SHORT_MONTHS, t.month.saturating_sub(1)),
            _ => name(&MONTHS, t.month.saturating_sub(1)),
        },
        (Kind::Date, 'y') => match run {
            // the last two digits, with a leading zero for `yy`
            1 | 2 => n(t.year.rem_euclid(100) as u32),
            _ => format!("{:04}", t.year),
        },
        (Kind::Time, 'h') => n(hour12),
        (Kind::Time, 'H') => n(t.hour),
        (Kind::Time, 'm') => n(t.minute),
        (Kind::Time, 's') => n(t.second),
        (Kind::Time, 't') => {
            let half = if t.hour < 12 {
                key!("defaults-time-am")
            } else {
                key!("defaults-time-pm")
            };
            let half = half.text_for(language);
            // `t` is the first letter only
            half.chars()
                .take(if run == 1 { 1 } else { usize::MAX })
                .collect()
        }
        _ => return None,
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A clock that stands still.
    pub struct FixedClock(pub LocalTime);

    impl Clock for FixedClock {
        fn now(&self) -> LocalTime {
            self.0
        }
    }

    /// Thursday, 2026-10-15 09:05:07.
    pub fn thursday_morning() -> LocalTime {
        LocalTime {
            year: 2026,
            month: 10,
            day: 15,
            weekday: 4,
            hour: 9,
            minute: 5,
            second: 7,
        }
    }

    fn at(hour: u32) -> LocalTime {
        LocalTime {
            hour,
            ..thursday_morning()
        }
    }

    #[test]
    fn the_default_pictures() {
        // Sakura's default pictures (CShareData.cpp), with ja-JP names
        assert_eq!(
            format_date(&thursday_morning(), DEFAULT_DATE_PICTURE.text()),
            "2026年10月15日(木曜日)"
        );
        assert_eq!(
            format_time(&thursday_morning(), DEFAULT_TIME_PICTURE.text()),
            "午前09時05分07秒"
        );
        assert_eq!(
            format_time(&at(15), DEFAULT_TIME_PICTURE.text()),
            "午後03時05分07秒"
        );
    }

    #[test]
    fn date_letters() {
        let t = thursday_morning();
        assert_eq!(format_date(&t, "d dd ddd dddd"), "15 15 木 木曜日");
        assert_eq!(format_date(&t, "M MM MMM MMMM"), "10 10 10月 10月");
        assert_eq!(format_date(&t, "y yy yyyy"), "26 26 2026");
        let early = LocalTime {
            year: 2005,
            month: 3,
            day: 4,
            weekday: 0,
            ..t
        };
        assert_eq!(
            format_date(&early, "d dd M MM y yy yyyy"),
            "4 04 3 03 5 05 2005"
        );
        assert_eq!(format_date(&early, "dddd"), "日曜日");
        assert_eq!(format_date(&early, "yyyy/MM/dd"), "2005/03/04");
    }

    #[test]
    fn time_letters() {
        let t = thursday_morning();
        assert_eq!(
            format_time(&t, "h hh H HH m mm s ss"),
            "9 09 9 09 5 05 7 07"
        );
        assert_eq!(format_time(&at(0), "h hh H HH"), "12 12 0 00");
        assert_eq!(format_time(&at(12), "h t tt"), "12 午 午後");
        assert_eq!(format_time(&at(23), "h HH tt"), "11 23 午後");
        assert_eq!(format_time(&at(11), "tt"), "午前");
    }

    #[test]
    fn the_names_and_the_default_pictures_in_english() {
        let date = |t: &LocalTime, picture: &str| {
            format_picture(t, picture, Kind::Date, Language::English)
        };
        let time = |t: &LocalTime, picture: &str| {
            format_picture(t, picture, Kind::Time, Language::English)
        };
        let t = thursday_morning();
        let date_picture = DEFAULT_DATE_PICTURE.text_for(Language::English);
        let time_picture = DEFAULT_TIME_PICTURE.text_for(Language::English);
        assert_eq!(date(&t, date_picture), "10/15/2026 Thursday");
        assert_eq!(time(&t, time_picture), "09:05:07 AM");
        assert_eq!(time(&at(15), time_picture), "03:05:07 PM");
        assert_eq!(
            date(&t, "ddd dddd MM MMM MMMM"),
            "Thu Thursday 10 Oct October"
        );
        assert_eq!(time(&t, "t tt"), "A AM");
        assert_eq!(time(&at(12), "t tt"), "P PM");
    }

    #[test]
    fn the_names_and_the_default_pictures_in_chinese() {
        const CHINESE: Language = Language::SimplifiedChinese;
        let date =
            |picture: &str| format_picture(&thursday_morning(), picture, Kind::Date, CHINESE);
        let time = |t: &LocalTime, picture: &str| format_picture(t, picture, Kind::Time, CHINESE);
        assert_eq!(
            date(DEFAULT_DATE_PICTURE.text_for(CHINESE)),
            "2026年10月15日 星期四"
        );
        assert_eq!(
            time(&at(15), DEFAULT_TIME_PICTURE.text_for(CHINESE)),
            "15:05:07"
        );
        assert_eq!(date("ddd MMM MMMM"), "周四 10月 十月");
        assert_eq!(time(&at(9), "t tt"), "上 上午");
        assert_eq!(time(&at(15), "t tt"), "下 下午");
    }

    #[test]
    fn the_names_and_the_default_pictures_in_korean() {
        const KOREAN: Language = Language::Korean;
        let date = |picture: &str| format_picture(&thursday_morning(), picture, Kind::Date, KOREAN);
        let time = |t: &LocalTime, picture: &str| format_picture(t, picture, Kind::Time, KOREAN);
        assert_eq!(
            date(DEFAULT_DATE_PICTURE.text_for(KOREAN)),
            "2026년 10월 15일 목요일"
        );
        assert_eq!(
            time(&at(15), DEFAULT_TIME_PICTURE.text_for(KOREAN)),
            "오후 3:05:07"
        );
        assert_eq!(date("ddd MMM MMMM"), "목 10월 10월");
    }

    #[test]
    fn the_names_and_the_default_pictures_in_french() {
        const FRENCH: Language = Language::French;
        let date = |picture: &str| format_picture(&thursday_morning(), picture, Kind::Date, FRENCH);
        let time = |t: &LocalTime, picture: &str| format_picture(t, picture, Kind::Time, FRENCH);
        assert_eq!(
            date(DEFAULT_DATE_PICTURE.text_for(FRENCH)),
            "jeudi 15 octobre 2026"
        );
        assert_eq!(
            time(&at(15), DEFAULT_TIME_PICTURE.text_for(FRENCH)),
            "15:05:07"
        );
        assert_eq!(date("ddd d MMM"), "jeu. 15 oct.");
    }

    #[test]
    fn the_names_and_the_default_pictures_in_spanish() {
        const SPANISH: Language = Language::Spanish;
        let date =
            |picture: &str| format_picture(&thursday_morning(), picture, Kind::Date, SPANISH);
        let time = |picture: &str| format_picture(&at(15), picture, Kind::Time, SPANISH);
        assert_eq!(
            date(DEFAULT_DATE_PICTURE.text_for(SPANISH)),
            "jueves, 15 de octubre de 2026"
        );
        assert_eq!(time(DEFAULT_TIME_PICTURE.text_for(SPANISH)), "15:05:07");
        assert_eq!(time("t tt"), "p p. m.");
        assert_eq!(date("ddd d MMM"), "jue 15 oct");
    }

    #[test]
    fn the_names_and_the_default_pictures_in_german() {
        const GERMAN: Language = Language::German;
        let date = |picture: &str| format_picture(&thursday_morning(), picture, Kind::Date, GERMAN);
        let time = |t: &LocalTime, picture: &str| format_picture(t, picture, Kind::Time, GERMAN);
        assert_eq!(
            date(DEFAULT_DATE_PICTURE.text_for(GERMAN)),
            "Donnerstag, 15. Oktober 2026"
        );
        assert_eq!(
            time(&at(15), DEFAULT_TIME_PICTURE.text_for(GERMAN)),
            "15:05:07"
        );
        assert_eq!(date("ddd d. MMM"), "Do 15. Okt");
    }

    #[test]
    fn the_names_and_the_default_pictures_in_portuguese() {
        const PORTUGUESE: Language = Language::Portuguese;
        let date =
            |picture: &str| format_picture(&thursday_morning(), picture, Kind::Date, PORTUGUESE);
        let time =
            |t: &LocalTime, picture: &str| format_picture(t, picture, Kind::Time, PORTUGUESE);
        assert_eq!(
            date(DEFAULT_DATE_PICTURE.text_for(PORTUGUESE)),
            "quinta-feira, 15 de outubro de 2026"
        );
        assert_eq!(
            time(&at(15), DEFAULT_TIME_PICTURE.text_for(PORTUGUESE)),
            "15:05:07"
        );
        assert_eq!(date("ddd d MMM"), "qui. 15 out.");
    }

    #[test]
    fn quotes_and_other_chars() {
        let t = thursday_morning();
        assert_eq!(format_date(&t, "yyyy'-'MM'-'dd"), "2026-10-15");
        // letters in quotes are text, and two quotes are one quote
        assert_eq!(format_date(&t, "'yyyy it''s' d"), "yyyy it's 15");
        // two quotes outside quoted text are a quote too
        assert_eq!(format_time(&t, "HH''mm"), "09'05");
        // the letters of the other kind and unknown letters are copied
        assert_eq!(format_date(&t, "h:m g"), "h:m g");
        assert_eq!(format_time(&t, "d/M H:mm"), "d/M 9:05");
        // an open quote runs to the end
        assert_eq!(format_date(&t, "d 'abc"), "15 abc");
        assert_eq!(format_date(&t, ""), "");
    }

    #[test]
    fn the_system_clock_gives_a_valid_time() {
        let t = SystemClock.now();
        assert!((1..=12).contains(&t.month));
        assert!((1..=31).contains(&t.day));
        assert!(t.weekday < 7);
        assert!(t.hour < 24 && t.minute < 60 && t.second < 62);
        assert!(t.year >= 2026);
    }
}
