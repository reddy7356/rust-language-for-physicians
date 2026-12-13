mod assessment;
mod patient;
mod vitals;

use patient::Patient;
use vitals::Vitals;

fn main() {
    let samples = [
        ("Avery", "72", Some("98")),
        ("Blair", "115", None),
        ("Casey", "not-a-number", Some("95")),
        ("Drew", "125", Some("90")),
    ];

    let mut patients = Vec::new();
    for (name, heart_rate, oxygen_saturation) in samples {
        match Vitals::from_text(heart_rate, oxygen_saturation) {
            Ok(vitals) => patients.push(Patient::new(name, vitals)),
            Err(error) => println!("Could not load {name}: {error}"),
        }
    }

    for patient in &patients {
        patient.print_report();
    }
}
