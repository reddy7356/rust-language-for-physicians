use crate::vitals::Vitals;

#[derive(Debug, PartialEq, Eq)]
pub enum Finding {
    HeartRateExampleThreshold,
    OxygenExampleThreshold,
    OxygenNotRecorded,
}

pub fn assess(vitals: &Vitals) -> Vec<Finding> {
    let mut findings = Vec::new();

    if vitals.heart_rate >= 120 {
        findings.push(Finding::HeartRateExampleThreshold);
    }

    match vitals.oxygen_saturation {
        Some(value) if value <= 92 => findings.push(Finding::OxygenExampleThreshold),
        None => findings.push(Finding::OxygenNotRecorded),
        Some(_) => {}
    }

    findings
}

#[cfg(test)]
mod tests {
    use super::{assess, Finding};
    use crate::vitals::Vitals;

    #[test]
    fn checks_heart_rate_example_boundary() {
        let below = Vitals::from_text("119", Some("98")).unwrap();
        let at = Vitals::from_text("120", Some("98")).unwrap();
        let above = Vitals::from_text("121", Some("98")).unwrap();
        assert!(assess(&below).is_empty());
        assert_eq!(assess(&at), vec![Finding::HeartRateExampleThreshold]);
        assert_eq!(assess(&above), vec![Finding::HeartRateExampleThreshold]);
    }

    #[test]
    fn checks_oxygen_example_boundary_and_missing_value() {
        let below = Vitals::from_text("72", Some("91")).unwrap();
        let at = Vitals::from_text("72", Some("92")).unwrap();
        let above = Vitals::from_text("72", Some("93")).unwrap();
        let missing = Vitals::from_text("72", None).unwrap();
        assert_eq!(assess(&below), vec![Finding::OxygenExampleThreshold]);
        assert_eq!(assess(&at), vec![Finding::OxygenExampleThreshold]);
        assert!(assess(&above).is_empty());
        assert_eq!(assess(&missing), vec![Finding::OxygenNotRecorded]);
    }

    #[test]
    fn retains_multiple_findings() {
        let vitals = Vitals::from_text("125", Some("90")).unwrap();
        assert_eq!(
            assess(&vitals),
            vec![
                Finding::HeartRateExampleThreshold,
                Finding::OxygenExampleThreshold
            ]
        );
    }
}
