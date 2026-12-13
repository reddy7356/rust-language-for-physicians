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
    }
}
