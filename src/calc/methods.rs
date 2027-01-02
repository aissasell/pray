use crate::domain::options::CalculationMethod;

/// Specifies how a twilight event (Maghrib or Isha) is determined.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TwilightSpec {
    /// Solar depression angle in degrees below the horizon (positive value, e.g., `17.0`).
    Angle(f64),
    /// Fixed number of minutes after astronomical sunset.
    MinutesAfterSunset(i64),
}

/// Rule defining the end of the Islamic night for midnight and thirds calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MidnightMode {
    /// Sunset to next Fajr/Sunrise standard convention (sunset to next sunrise).
    Standard,
    /// Jafari/Tehran convention (sunset to next Fajr).
    Jafari,
}

/// Astronomical parameters for a [`CalculationMethod`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MethodParams {
    /// Fajr solar depression angle in degrees below the horizon.
    pub fajr_angle: f64,
    /// Maghrib rule (0 minutes after sunset for most Sunni methods; angle for Jafari/Tehran).
    pub maghrib: TwilightSpec,
    /// Isha rule (depression angle or minutes after sunset/Maghrib).
    pub isha: TwilightSpec,
    /// Optional Ramadan-specific Isha override in minutes after Maghrib (Umm al-Qura = 120).
    pub isha_ramadan_mins: Option<i64>,
    /// Night boundary mode for midnight / first third / last third.
    pub midnight_mode: MidnightMode,
    /// Safety offset in minutes added after true solar transit for Dhuhr.
    pub dhuhr_offset_mins: i64,
}

impl MethodParams {
    /// Returns the astronomical parameters for the given calculation method.
    pub fn for_method(method: CalculationMethod) -> Self {
        match method {
            CalculationMethod::Jafari => Self {
                fajr_angle: 16.0,
                maghrib: TwilightSpec::Angle(4.0),
                isha: TwilightSpec::Angle(14.0),
                isha_ramadan_mins: None,
                midnight_mode: MidnightMode::Jafari,
                dhuhr_offset_mins: 0,
            },
            CalculationMethod::Karachi => Self::standard(18.0, 18.0),
            CalculationMethod::Isna => Self::standard(15.0, 15.0),
            CalculationMethod::Mwl => Self::standard(18.0, 17.0),
            CalculationMethod::Makkah => Self {
                fajr_angle: 18.5,
                maghrib: TwilightSpec::MinutesAfterSunset(0),
                isha: TwilightSpec::MinutesAfterSunset(90),
                isha_ramadan_mins: Some(120),
                midnight_mode: MidnightMode::Standard,
                dhuhr_offset_mins: 0,
            },
            CalculationMethod::Egypt => Self::standard(19.5, 17.5),
            CalculationMethod::Tehran => Self {
                fajr_angle: 17.7,
                maghrib: TwilightSpec::Angle(4.5),
                isha: TwilightSpec::Angle(14.0),
                isha_ramadan_mins: None,
                midnight_mode: MidnightMode::Jafari,
                dhuhr_offset_mins: 0,
            },
            CalculationMethod::Gulf => Self {
                fajr_angle: 19.5,
                maghrib: TwilightSpec::MinutesAfterSunset(0),
                isha: TwilightSpec::MinutesAfterSunset(90),
                isha_ramadan_mins: None,
                midnight_mode: MidnightMode::Standard,
                dhuhr_offset_mins: 0,
            },
            CalculationMethod::Kuwait => Self::standard(18.0, 17.5),
            CalculationMethod::Qatar => Self {
                fajr_angle: 18.0,
                maghrib: TwilightSpec::MinutesAfterSunset(0),
                isha: TwilightSpec::MinutesAfterSunset(90),
                isha_ramadan_mins: None,
                midnight_mode: MidnightMode::Standard,
                dhuhr_offset_mins: 0,
            },
            CalculationMethod::Singapore => Self::standard(20.0, 18.0),
            CalculationMethod::France => Self::standard(12.0, 12.0),
            CalculationMethod::Turkey => Self::standard(18.0, 17.0),
            CalculationMethod::Russia => Self::standard(16.0, 15.0),
            CalculationMethod::Moonsighting => Self {
                fajr_angle: 18.0,
                maghrib: TwilightSpec::MinutesAfterSunset(3),
                isha: TwilightSpec::Angle(18.0),
                isha_ramadan_mins: None,
                midnight_mode: MidnightMode::Standard,
                dhuhr_offset_mins: 5,
            },
            CalculationMethod::Dubai => Self::standard(18.2, 18.2),
            CalculationMethod::Jakim => Self::standard(20.0, 18.0),
            CalculationMethod::Tunisia => Self::standard(18.0, 18.0),
            CalculationMethod::Algeria => Self::standard(18.0, 17.0),
            CalculationMethod::Kemenag => Self::standard(20.0, 18.0),
            CalculationMethod::Morocco => Self::standard(19.0, 17.0),
            CalculationMethod::Portugal => Self {
                fajr_angle: 18.0,
                maghrib: TwilightSpec::MinutesAfterSunset(3),
                isha: TwilightSpec::MinutesAfterSunset(77),
                isha_ramadan_mins: None,
                midnight_mode: MidnightMode::Standard,
                dhuhr_offset_mins: 0,
            },
            CalculationMethod::Jordan => Self {
                fajr_angle: 18.0,
                maghrib: TwilightSpec::MinutesAfterSunset(5),
                isha: TwilightSpec::Angle(18.0),
                isha_ramadan_mins: None,
                midnight_mode: MidnightMode::Standard,
                dhuhr_offset_mins: 0,
            },
        }
    }

    const fn standard(fajr_angle: f64, isha_angle: f64) -> Self {
        Self {
            fajr_angle,
            maghrib: TwilightSpec::MinutesAfterSunset(0),
            isha: TwilightSpec::Angle(isha_angle),
            isha_ramadan_mins: None,
            midnight_mode: MidnightMode::Standard,
            dhuhr_offset_mins: 0,
        }
    }
}
