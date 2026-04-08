use crate::types::Attributes;
use std::collections::HashMap;
use uuid::Uuid;

pub fn create_uuid() -> String {
    Uuid::new_v4().to_string()
}

pub fn now_iso() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    format!("{}.{:03}Z", chrono_like_seconds(now.as_secs()), now.subsec_millis())
}

fn chrono_like_seconds(seconds: u64) -> String {
    use std::time::{Duration, UNIX_EPOCH};

    let timestamp = UNIX_EPOCH + Duration::from_secs(seconds);
    let datetime: chrono_stub::DateTime = timestamp.into();
    datetime.to_rfc3339()
}

pub fn merge_attributes(
    current: Option<&Attributes>,
    incoming: Option<&Attributes>,
    replace: bool,
) -> Attributes {
    if replace {
        return incoming.cloned().unwrap_or_default();
    }

    let mut merged = current.cloned().unwrap_or_else(HashMap::new);
    if let Some(incoming) = incoming {
        for (key, value) in incoming {
            merged.insert(key.clone(), value.clone());
        }
    }

    merged
}

mod chrono_stub {
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    pub struct DateTime(SystemTime);

    impl From<SystemTime> for DateTime {
        fn from(value: SystemTime) -> Self {
            Self(value)
        }
    }

    impl DateTime {
        pub fn to_rfc3339(&self) -> String {
            let duration = self
                .0
                .duration_since(UNIX_EPOCH)
                .unwrap_or(Duration::from_secs(0));
            let secs = duration.as_secs() as i64;
            let days = secs.div_euclid(86_400);
            let secs_of_day = secs.rem_euclid(86_400);

            let (year, month, day) = civil_from_days(days);
            let hour = secs_of_day / 3600;
            let minute = (secs_of_day % 3600) / 60;
            let second = secs_of_day % 60;

            format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}")
        }
    }

    fn civil_from_days(days: i64) -> (i64, i64, i64) {
        let z = days + 719_468;
        let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = mp + if mp < 10 { 3 } else { -9 };
        let year = y + if m <= 2 { 1 } else { 0 };
        (year, m, d)
    }
}
