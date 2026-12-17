//! Sets each sensitivity given as an argument in turn, printing presses for 15 seconds after each one.
//! Lower values react to a lighter press, higher values need a firmer one.
//! The device is left on the last value, for example: `cargo run --example pedal_sensitivity -- 10 90 50`
//! Use commas to set the left, middle and right pedal separately: `cargo run --example pedal_sensitivity -- 10,50,90`

use std::sync::Arc;
use std::time::{Duration, Instant};

use elgato_streamdeck::info::Kind;
use elgato_streamdeck::{DeviceStateUpdate, StreamDeck, list_devices, new_hidapi};

fn main() {
    let mut steps: Vec<Vec<u8>> = std::env::args()
        .skip(1)
        .map(|arg| arg.split(',').map(|value| value.parse().expect("Sensitivity must be a number from 0 to 100")).collect())
        .collect();
    if steps.is_empty() {
        steps = vec![vec![10], vec![90]];
    }

    let hid = new_hidapi().expect("Failed to create HidApi instance");
    let (kind, serial) = list_devices(&hid).into_iter().find(|(kind, _)| *kind == Kind::Pedal).expect("No Stream Deck Pedal found");

    let device = Arc::new(StreamDeck::connect(&hid, kind, &serial).expect("Failed to connect"));
    let reader = device.get_reader();

    for step in steps {
        if let [value] = step[..] {
            device.set_pedal_sensitivity(value).unwrap();
        } else {
            for (pedal, value) in step.iter().enumerate() {
                device.set_single_pedal_sensitivity(pedal as u8, *value).unwrap();
            }
        }
        println!("Sensitivity set to {:?}, press the pedals", step);

        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(15) {
            for update in reader.read(Some(Duration::from_millis(100))).unwrap() {
                match update {
                    DeviceStateUpdate::ButtonDown(pedal) => println!("Pedal {} down", pedal),
                    DeviceStateUpdate::ButtonUp(pedal) => println!("Pedal {} up", pedal),
                    _ => {}
                }
            }
        }
    }
}
