pub mod date_serde {
    use jiff::civil::Date;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S>(date: &Option<Date>, s: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        if let Some(ref d) = *date {
            return s.serialize_str(&d.strftime("%Y-%m-%d").to_string());
        }
        s.serialize_none()
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<Date>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: Option<String> = Option::deserialize(deserializer)?;
        if let Some(s) = s {
            if let Ok(us_date) = Date::strptime("%m-%d-%Y", &s) {
                return Ok(Some(us_date));
            } else if let Ok(us_date2) = Date::strptime("%m/%d/%Y", &s) {
                return Ok(Some(us_date2));
            } else {
                return Ok(Some(
                    Date::strptime("%Y-%m-%d", &s).map_err(serde::de::Error::custom)?,
                ));
            }
        }
        Ok(None)
    }
}
