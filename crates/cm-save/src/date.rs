use crate::{Result, invalid};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct Date {
    year: i16,
    month: u8,
    day: u8,
}

impl Date {
    pub(crate) fn from_calendar_ordinal(ordinal_and_year: [u8; 4]) -> Option<Self> {
        let year = i16::from_le_bytes([ordinal_and_year[2], ordinal_and_year[3]]);
        let mut bytes = [0; 8];
        bytes[..4].copy_from_slice(&ordinal_and_year);
        bytes[4..].copy_from_slice(&i32::from(is_leap(year)).to_le_bytes());
        Self::decode(bytes)
    }

    pub(crate) fn year(self) -> i16 {
        self.year
    }
    pub(crate) fn decode(bytes: [u8; 8]) -> Option<Self> {
        let year = i16::from_le_bytes([bytes[2], bytes[3]]);
        let mut ordinal = i16::from_le_bytes([bytes[0], bytes[1]]);
        let leap = i32::from_le_bytes(bytes[4..].try_into().unwrap());
        if !(1..=9999).contains(&year) || ordinal < 0 || !(0..=1).contains(&leap) {
            return None;
        }
        for (month, length) in month_lengths(leap == 1).into_iter().enumerate() {
            if ordinal < i16::from(length) {
                let day = ordinal as u8 + 1;
                if day > month_lengths(is_leap(year))[month] {
                    return None;
                }
                return Some(Self {
                    year,
                    month: month as u8 + 1,
                    day,
                });
            }
            ordinal -= i16::from(length);
        }
        None
    }

    pub(crate) fn parse(text: &str) -> Result<Self> {
        let invalid_date = || invalid("Informe uma data de nascimento válida.");
        let [y1, y2, y3, y4, b'-', m1, m2, b'-', d1, d2] = *text.as_bytes() else {
            return Err(invalid_date());
        };
        let [year, month, day] =
            [[y1, y2, y3, y4].as_slice(), &[m1, m2], &[d1, d2]].map(|digits| {
                digits.iter().try_fold(0_i16, |value, digit| {
                    digit
                        .is_ascii_digit()
                        .then(|| value * 10 + i16::from(digit - b'0'))
                })
            });
        let (Some(year), Some(month @ 1..=12), Some(day @ 1..=31)) = (year, month, day) else {
            return Err(invalid_date());
        };
        if year == 0 || day > i16::from(month_lengths(is_leap(year))[month as usize - 1]) {
            return Err(invalid_date());
        }
        Ok(Self {
            year,
            month: month as u8,
            day: day as u8,
        })
    }

    pub(crate) fn iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    pub(crate) fn month_year_after(self, months: u8) -> Option<String> {
        let month_index = i16::from(self.month - 1) + i16::from(months);
        let year = self.year + month_index / 12;
        (year <= 9999).then(|| format!("{:02}/{year:04}", month_index % 12 + 1))
    }

    pub(crate) fn add_years(self, years: u8) -> Option<Self> {
        let year = self
            .year
            .checked_add(i16::from(years))
            .filter(|&year| year <= 9999)?;
        let day = self
            .day
            .min(month_lengths(is_leap(year))[usize::from(self.month - 1)]);
        Some(Self { year, day, ..self })
    }

    pub(crate) fn add_months(self, months: u8) -> Option<Self> {
        let index = i16::from(self.month - 1) + i16::from(months);
        let year = self.year + index / 12;
        if year > 9999 {
            return None;
        }
        let month = (index % 12 + 1) as u8;
        let day = self
            .day
            .min(month_lengths(is_leap(year))[usize::from(month - 1)]);
        Some(Self { year, month, day })
    }

    pub(crate) fn season_year(self, start_ordinal: u16) -> u16 {
        let ordinal = u16::from_le_bytes(self.encode()[..2].try_into().unwrap());
        self.year as u16 - u16::from(ordinal < start_ordinal)
    }

    pub(crate) fn birth_record(self, current: Self) -> Result<[u8; 10]> {
        let age = self.age_at(current).ok_or_else(|| {
            invalid("A data de nascimento deve ser igual ou anterior à data da carreira.")
        })?;
        let mut bytes = [0; 10];
        bytes[..8].copy_from_slice(&self.encode());
        bytes[8..].copy_from_slice(&age.to_le_bytes());
        Ok(bytes)
    }

    pub(crate) fn age_at(self, current: Self) -> Option<i16> {
        (self <= current).then(|| {
            current.year
                - self.year
                - i16::from((current.month, current.day) < (self.month, self.day))
        })
    }

    pub(crate) fn encode(self) -> [u8; 8] {
        let ordinal = month_lengths(is_leap(self.year))[..self.month as usize - 1]
            .iter()
            .map(|&days| i16::from(days))
            .sum::<i16>()
            + i16::from(self.day)
            - 1;
        let mut bytes = [0; 8];
        bytes[..2].copy_from_slice(&ordinal.to_le_bytes());
        bytes[2..4].copy_from_slice(&self.year.to_le_bytes());
        bytes[4..].copy_from_slice(&i32::from(is_leap(self.year)).to_le_bytes());
        bytes
    }

    pub(crate) fn days_since(self, earlier: Self) -> i32 {
        let day_number = |date: Self| {
            let year = i32::from(date.year) - 1;
            let bytes = date.encode();
            year * 365 + year / 4 - year / 100
                + year / 400
                + i32::from(i16::from_le_bytes([bytes[0], bytes[1]]))
        };
        day_number(self) - day_number(earlier)
    }

    pub(crate) fn english_loan_window_open(self) -> bool {
        let monday = Self {
            year: 2000,
            month: 1,
            day: 3,
        };
        let distance = |month, day, weekday: i32| {
            let nominal = Self { month, day, ..self };
            let offset = (weekday - nominal.days_since(monday) + 3).rem_euclid(7) - 3;
            self.days_since(nominal) - offset
        };
        // The season spans the new year. Both the Tuesday opening and the Thursday
        // deadline use the nearest weekday to their respective calendar dates.
        distance(6, 2, 1) >= 0 || distance(3, 26, 3) <= 0
    }

    pub(crate) fn next_day(mut self) -> Option<Self> {
        let last = month_lengths(is_leap(self.year))[usize::from(self.month - 1)];
        if self.day < last {
            self.day += 1;
        } else {
            self.day = 1;
            if self.month < 12 {
                self.month += 1;
            } else {
                self.month = 1;
                self.year = self.year.checked_add(1).filter(|&year| year <= 9999)?;
            }
        }
        Some(self)
    }

    pub(crate) fn from_ordinal(year: i16, ordinal: i16) -> Option<Self> {
        let mut bytes = [0; 8];
        bytes[..2].copy_from_slice(&ordinal.to_le_bytes());
        bytes[2..4].copy_from_slice(&year.to_le_bytes());
        bytes[4] = u8::from(is_leap(year));
        Self::decode(bytes)
    }

    pub(crate) fn previous_day(self) -> Option<Self> {
        let ordinal = i16::from_le_bytes(self.encode()[..2].try_into().unwrap());
        if ordinal > 0 {
            Self::from_ordinal(self.year, ordinal - 1)
        } else {
            let year = self.year - 1;
            Self::from_ordinal(year, 364 + i16::from(is_leap(year)))
        }
    }
}

fn is_leap(year: i16) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

fn month_lengths(leap: bool) -> [u8; 12] {
    [
        31,
        28 + u8::from(leap),
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ]
}

#[cfg(test)]
mod tests {
    use super::Date;

    #[test]
    fn projected_month_counts_from_the_closing_month() {
        let date = Date::parse("2028-12-31").unwrap();
        assert_eq!(date.month_year_after(0).as_deref(), Some("12/2028"));
        assert_eq!(date.month_year_after(1).as_deref(), Some("01/2029"));
        let last = Date::parse("9999-12-01").unwrap();
        assert_eq!(last.month_year_after(1), None);
    }

    #[test]
    fn english_loan_window_follows_the_nearest_weekday_inclusively() {
        for (date, open) in [
            ("2000-05-29", false),
            ("2000-05-30", true),
            ("2001-06-04", false),
            ("2001-06-05", true),
            ("2001-12-31", true),
            ("2002-01-01", true),
            ("2002-03-28", true),
            ("2002-03-29", false),
            ("2002-06-03", false),
            ("2002-06-04", true),
            ("2004-02-29", true),
            ("2004-03-25", true),
            ("2004-03-26", false),
            ("2027-03-25", true),
            ("2027-03-26", false),
        ] {
            assert_eq!(
                Date::parse(date).unwrap().english_loan_window_open(),
                open,
                "{date}"
            );
        }
    }
}
