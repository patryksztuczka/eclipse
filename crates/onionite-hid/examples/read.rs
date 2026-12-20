use std::process::ExitCode;

use onionite_hid::{Bus, Port, Transport};
use onionite_protocol::{KEYS, Layer, Profile, Request};

#[allow(clippy::print_stdout)]
fn main() -> ExitCode {
    let keyboard = match Bus::new().and_then(|mut bus| bus.open()) {
        Ok(Some(keyboard)) => keyboard,
        Ok(None) => {
            eprintln!("no Onionite keyboard is connected");
            return ExitCode::FAILURE;
        }
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let started = std::time::Instant::now();
    let read = || -> Result<(), onionite_hid::Error> {
        let version = keyboard.send(&Request::ReadVersion)?.version();
        let timing = keyboard.send(&Request::ReadTiming)?.timing();
        let active = keyboard.send(&Request::ReadActiveProfile)?.active_profile();
        println!(
            "firmware {:04x}, debounce {} ms, active {:?}",
            version.firmware, timing.debounce_ms, active
        );
        for profile in Profile::ALL {
            let lighting = keyboard
                .send(&Request::ReadLighting(profile))?
                .lighting_record()
                .lighting();
            println!("profile {}: {:?}", profile.number(), lighting);
            for layer in Layer::ALL {
                let keymap = keyboard.send(&Request::ReadKeymap(profile, layer))?.keymap();
                let remapped: Vec<String> = KEYS
                    .iter()
                    .filter_map(|k| keymap.action(k.slot).map(|a| format!("{}={a:?}", k.id)))
                    .filter(|s| layer == Layer::Fn || !s.contains("Key("))
                    .collect();
                println!("  {layer:?}: {}", remapped.join(" "));
            }
        }
        Ok(())
    };
    match read() {
        Ok(()) => {
            println!("read in {:?}", started.elapsed());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
