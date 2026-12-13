pub struct Vitals {
    pub heart_rate: u16,
    pub oxygen_saturation: Option<u8>,
}

impl Vitals {
    pub fn from_text(heart_rate: &str, oxygen_saturation: Option<&str>) -> Result<Self, String> {
        let heart_rate = heart_rate
            .parse::<u16>()
            .map_err(|error| format!("invalid heart rate: {error}"))?;

        let oxygen_saturation = match oxygen_saturation {
            Some(text) => {
                let value = text
                    .parse::<u8>()
                    .map_err(|error| format!("invalid oxygen saturation: {error}"))?;
                if value > 100 {
                    return Err("oxygen saturation must be between 0 and 100".to_string());
                }
                Some(value)
            }
            None => None,
        };

        Ok(Self {
            heart_rate,
            oxygen_saturation,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Vitals;

    #[test]
    fn parses_recorded_and_missing_oxygen_saturation() {
        let recorded = Vitals::from_text("72", Some("98")).unwrap();
        assert_eq!(recorded.heart_rate, 72);
        assert_eq!(recorded.oxygen_saturation, Some(98));

        let missing = Vitals::from_text("115", None).unwrap();
        assert_eq!(missing.oxygen_saturation, None);
    }

    #[test]
    fn rejects_invalid_values() {
        assert!(Vitals::from_text("not-a-number", Some("95")).is_err());
        assert!(Vitals::from_text("72", Some("unknown")).is_err());
        assert!(Vitals::from_text("72", Some("101")).is_err());
    }

    #[test]
    fn accepts_percentage_boundaries() {
        assert_eq!(
            Vitals::from_text("72", Some("0"))
                .unwrap()
                .oxygen_saturation,
            Some(0)
        );
        assert_eq!(
            Vitals::from_text("72", Some("100"))
                .unwrap()
                .oxygen_saturation,
            Some(100)
        );
    }
}
