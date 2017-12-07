use settings::Settings;
use machine::Machine;

pub fn create_machines(settings: &Settings) -> Vec<Machine> {
    let mut output = Vec::new();

    for i in 0..settings.population {
        println!("Creating machine: {}", i);
        output.push(Machine::new(i));
    }

    return output;
}