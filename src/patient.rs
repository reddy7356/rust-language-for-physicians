use crate::assessment::{assess, Finding};
use crate::vitals::Vitals;

pub struct Patient {
    name: String,
    vitals: Vitals,
}

impl Patient {
    pub fn new(name: &str, vitals: Vitals) -> Self {
        Self {
            name: name.to_string(),
            vitals,
        }
    }

    pub fn print_report(&self) {
        println!("Patient: {}", self.name);
        println!("  Heart rate: {} bpm", self.vitals.heart_rate);
        match self.vitals.oxygen_saturation {
            Some(value) => println!("  Oxygen saturation: {value}%"),
            None => println!("  Oxygen saturation: not recorded"),
        }
        let findings = assess(&self.vitals);
        if findings.is_empty() {
            println!("  Example rules: no flags (not a clinical assessment)");
        }
        for finding in findings {
            match finding {
                Finding::HeartRateExampleThreshold => {
                    println!("  Example flag: heart rate is at least 120 bpm")
                }
                Finding::OxygenExampleThreshold => {
                    println!("  Example flag: oxygen saturation is at most 92%")
                }
                Finding::OxygenNotRecorded => {
                    println!("  Example rule: oxygen saturation is missing")
                }
            }
        }
    }
}
