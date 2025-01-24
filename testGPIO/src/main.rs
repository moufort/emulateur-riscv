use gpiod::chip::Chip;
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Charger le contrôleur GPIO (souvent nommé "gpiochip0")
    let mut chip = Chip::open("/dev/gpiochip0")?;

    // Choisir une ligne GPIO (ex. GPIO 20)
    let line_number = 20;
    let mut line = chip.get_line(line_number)?;

    // Configurer la ligne comme sortie
    line.request_output("gpio_control", false)?;

    // Allumer la broche (mettre à 1)
    line.set_value(1)?;
    println!("GPIO {} mis à 1", line_number);

    // Attendre 1 seconde
    std::thread::sleep(Duration::from_secs(1));

    // Éteindre la broche (mettre à 0)
    line.set_value(0)?;
    println!("GPIO {} mis à 0", line_number);

    Ok(())
}
