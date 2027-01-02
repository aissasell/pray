use chrono::{Datelike, NaiveDate};

use crate::domain::prayer::HijriDate;

const HIJRI_MONTHS: [(&str, &str); 12] = [
    ("Muharram", "مُحَرَّم"),
    ("Safar", "صَفَر"),
    ("Rabi' al-Awwal", "رَبِيع الأَوَّل"),
    ("Rabi' al-Thani", "رَبِيع الثَّانِي"),
    ("Jumada al-Ula", "جُمَادَى الأُولَى"),
    ("Jumada al-Thani", "جُمَادَى الآخِرَة"),
    ("Rajab", "رَجَب"),
    ("Sha'ban", "شَعْبَان"),
    ("Ramadan", "رَمَضَان"),
    ("Shawwal", "شَوَّال"),
    ("Dhu al-Qi'dah", "ذُو القَعْدَة"),
    ("Dhu al-Hijjah", "ذُو الحِجَّة"),
];

/// Converts a Gregorian [`NaiveDate`] to an approximate tabular Hijri date
/// using the astronomical/Kuwaiti epoch (`1948439`), applying `shift_days` prior
/// to conversion so month and year boundaries roll over cleanly.
pub fn gregorian_to_hijri(date: NaiveDate, shift_days: i8) -> HijriDate {
    let jdn = gregorian_to_jdn(date) + i64::from(shift_days);

    let l = jdn - 1_948_439 + 10_632;
    let n = (l - 1) / 10_631;
    let l = l - 10_631 * n + 354;
    let j = ((10_985 - l) / 5_316) * ((50 * l) / 17_719) + (l / 5_670) * ((43 * l) / 15_238);
    let l = l - ((30 - j) / 15) * ((17_719 * j) / 50) - (j / 16) * ((15_238 * j) / 43) + 29;
    let month = (24 * l) / 709;
    let day = l - (709 * month) / 24;
    let year = 30 * n + j - 30;

    let month_idx = month.clamp(1, 12) as usize - 1;
    let (month_en, month_ar) = HIJRI_MONTHS[month_idx];

    HijriDate {
        day: day.to_string(),
        month_number: month.clamp(1, 12) as u8,
        month_name_en: month_en.to_string(),
        month_name_ar: Some(month_ar.to_string()),
        year: year.to_string(),
        designation: "AH".to_string(),
    }
}

fn gregorian_to_jdn(date: NaiveDate) -> i64 {
    let y = i64::from(date.year());
    let m = i64::from(date.month());
    let d = i64::from(date.day());

    let a = (14 - m) / 12;
    let y_adj = y + 4_800 - a;
    let m_adj = m + 12 * a - 3;

    d + (153 * m_adj + 2) / 5 + 365 * y_adj + y_adj / 4 - y_adj / 100 + y_adj / 400 - 32_045
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_verified_december_2026_fixtures() {
        let d20 = NaiveDate::from_ymd_opt(2026, 12, 20).expect("valid date");
        let h20 = gregorian_to_hijri(d20, 0);
        assert_eq!(h20.day, "11");
        assert_eq!(h20.month_number, 7);
        assert_eq!(h20.month_name_en, "Rajab");
        assert_eq!(h20.year, "1448");
        assert_eq!(h20.designation, "AH");

        let d22 = NaiveDate::from_ymd_opt(2026, 12, 22).expect("valid date");
        let h22 = gregorian_to_hijri(d22, 0);
        assert_eq!(h22.day, "13");
        assert_eq!(h22.month_number, 7);
        assert_eq!(h22.year, "1448");
    }

    #[test]
    fn shift_rolls_over_month_boundary() {
        // 1 Jumada al-Thani -> -1 becomes end of Jumada al-Ula; find exact boundary dynamically.
        let d = NaiveDate::from_ymd_opt(2026, 12, 10).expect("valid date");
        let base = gregorian_to_hijri(d, 0);
        assert_eq!(base.day, "1");
        let prev = gregorian_to_hijri(d, -1);
        assert_ne!(prev.month_number, base.month_number);
        assert!(prev.day == "29" || prev.day == "30");
    }
}
