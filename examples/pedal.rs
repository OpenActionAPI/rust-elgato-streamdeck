use std::thread::sleep;
use std::time::Duration;

use elgato_streamdeck::info::Kind;
use elgato_streamdeck::{StreamDeck, list_devices, new_hidapi};

fn main() {
    let hid = new_hidapi().expect("Failed to create HidApi instance");

    let (kind, serial) = list_devices(&hid).into_iter().find(|(kind, _)| *kind == Kind::Pedal).expect("No Stream Deck Pedal found");

    let device = StreamDeck::connect(&hid, kind, &serial).expect("Failed to connect");

    // Cycle the status LED through a few colors, finishing on white
    for (name, red, green, blue) in [("red", 255, 0, 0), ("green", 0, 255, 0), ("blue", 0, 0, 255), ("off", 0, 0, 0), ("white", 255, 255, 255)] {
        println!("Setting LED to {}", name);
        device.set_pedal_led_color(red, green, blue).unwrap();
        sleep(Duration::from_secs(2));
    }
}
