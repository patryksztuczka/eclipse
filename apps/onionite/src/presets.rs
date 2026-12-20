use onionite_protocol::{Action, Keymap, Layer, factory_keymap, key_by_id};

const LEFT_GUI: u8 = 0xe3;
const LEFT_ALT: u8 = 0xe2;

const MAC_LAYOUT: [(&str, Action); 2] = [
    ("AltLeft", Action::Key(LEFT_GUI)),
    ("MetaLeft", Action::Key(LEFT_ALT)),
];

fn slot(id: &str) -> Option<usize> {
    key_by_id(id).map(|k| k.slot)
}

pub fn has_mac_layout(base: &Keymap) -> bool {
    MAC_LAYOUT
        .iter()
        .all(|(id, action)| slot(id).and_then(|s| base.action(s)) == Some(*action))
}

pub fn with_mac_layout(base: &Keymap) -> Keymap {
    let mut keymap = base.clone();
    for (id, action) in MAC_LAYOUT {
        if let Some(slot) = slot(id) {
            keymap.set(slot, action);
        }
    }
    keymap
}

pub fn without_mac_layout(base: &Keymap) -> Keymap {
    let factory = factory_keymap(Layer::Base, base);
    let mut keymap = base.clone();
    for (id, _) in MAC_LAYOUT {
        if let Some(slot) = slot(id)
            && let Some(action) = factory.action(slot)
        {
            keymap.set(slot, action);
        }
    }
    keymap
}

pub fn changed_keys(keymap: &Keymap, layer: Layer) -> usize {
    factory_keymap(layer, keymap).changed_slots(keymap).len()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn factory_base() -> Keymap {
        let blank = Keymap::from_bytes([0; onionite_protocol::KEYMAP_BYTES]);
        factory_keymap(Layer::Base, &blank)
    }

    #[test]
    fn the_mac_layout_puts_command_next_to_the_space_bar_and_undoes_cleanly() {
        let factory = factory_base();
        assert!(!has_mac_layout(&factory));
        let mac = with_mac_layout(&factory);
        assert!(has_mac_layout(&mac));
        assert_eq!(mac.action(23), Some(Action::Key(LEFT_GUI)));
        assert_eq!(changed_keys(&mac, Layer::Base), 2);
        assert_eq!(without_mac_layout(&mac), factory);
    }

    #[test]
    fn the_right_alt_stays_an_option_key_for_polish_letters() {
        let mac = with_mac_layout(&factory_base());
        let right_alt = key_by_id("AltRight").map(|k| k.slot).and_then(|s| mac.action(s));
        assert_eq!(right_alt, Some(Action::Key(0xe6)));
    }
}
