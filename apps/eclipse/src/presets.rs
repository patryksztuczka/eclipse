use eclipse_protocol::{Action, ConsumerCode, Keymap, Layer, Mods, factory_keymap, key_by_id};

const LEFT_GUI: u8 = 0xe3;
const LEFT_ALT: u8 = 0xe2;

const MAC_LAYOUT: [(&str, Action); 2] = [
    ("AltLeft", Action::Key(LEFT_GUI)),
    ("MetaLeft", Action::Key(LEFT_ALT)),
];

pub const BRIGHTNESS_DOWN: Action = Action::Key(0x69);
pub const BRIGHTNESS_UP: Action = Action::Key(0x6a);
pub const MISSION_CONTROL: Action = Action::Combo {
    mods: Mods::CTRL,
    usage: 0x52,
};
pub const SPOTLIGHT: Action = Action::Combo {
    mods: Mods::META,
    usage: 0x2c,
};
pub const DICTATION: Action = Action::Key(0x6d);
pub const DO_NOT_DISTURB: Action = Action::Key(0x6e);

const F_KEYS: [&str; 12] = [
    "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12",
];

const MAC_FUNCTION_ROW: [Action; 12] = [
    BRIGHTNESS_DOWN,
    BRIGHTNESS_UP,
    MISSION_CONTROL,
    SPOTLIGHT,
    DICTATION,
    DO_NOT_DISTURB,
    Action::Consumer(ConsumerCode::PREVIOUS),
    Action::Consumer(ConsumerCode::PLAY_PAUSE),
    Action::Consumer(ConsumerCode::NEXT),
    Action::Consumer(ConsumerCode::MUTE),
    Action::Consumer(ConsumerCode::VOLUME_DOWN),
    Action::Consumer(ConsumerCode::VOLUME_UP),
];

const F1_USAGE: u8 = 0x3a;

fn f_key(index: usize) -> Action {
    Action::Key(F1_USAGE + index as u8)
}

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

pub fn has_mac_function_row(base: &Keymap, fn_layer: &Keymap) -> bool {
    F_KEYS.iter().enumerate().all(|(i, id)| {
        let slot = slot(id);
        slot.and_then(|s| base.action(s)) == Some(MAC_FUNCTION_ROW[i])
            && slot.and_then(|s| fn_layer.action(s)) == Some(f_key(i))
    })
}

pub fn with_mac_function_row(base: &Keymap, fn_layer: &Keymap) -> (Keymap, Keymap) {
    let (mut base, mut fn_layer) = (base.clone(), fn_layer.clone());
    for (i, id) in F_KEYS.iter().enumerate() {
        if let Some(slot) = slot(id) {
            base.set(slot, MAC_FUNCTION_ROW[i]);
            fn_layer.set(slot, f_key(i));
        }
    }
    (base, fn_layer)
}

pub fn without_mac_function_row(base: &Keymap, fn_layer: &Keymap) -> (Keymap, Keymap) {
    let factory_base = factory_keymap(Layer::Base, base);
    let factory_fn = factory_keymap(Layer::Fn, fn_layer);
    let (mut base, mut fn_layer) = (base.clone(), fn_layer.clone());
    for id in F_KEYS {
        if let Some(slot) = slot(id) {
            if let Some(action) = factory_base.action(slot) {
                base.set(slot, action);
            }
            if let Some(action) = factory_fn.action(slot) {
                fn_layer.set(slot, action);
            }
        }
    }
    (base, fn_layer)
}

pub fn changed_keys(keymap: &Keymap, layer: Layer) -> usize {
    factory_keymap(layer, keymap).changed_slots(keymap).len()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn factory_base() -> Keymap {
        let blank = Keymap::from_bytes([0; eclipse_protocol::KEYMAP_BYTES]);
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

    fn factory_fn() -> Keymap {
        let blank = Keymap::from_bytes([0; eclipse_protocol::KEYMAP_BYTES]);
        factory_keymap(Layer::Fn, &blank)
    }

    #[test]
    fn the_mac_function_row_puts_mac_actions_on_f1_to_f12_and_plain_f_keys_under_fn() {
        let (base, fn_layer) = (factory_base(), factory_fn());
        assert!(!has_mac_function_row(&base, &fn_layer));
        let (mac_base, mac_fn) = with_mac_function_row(&base, &fn_layer);
        assert!(has_mac_function_row(&mac_base, &mac_fn));
        let at = |keymap: &Keymap, id| slot(id).and_then(|s| keymap.action(s));
        assert_eq!(at(&mac_base, "F1"), Some(BRIGHTNESS_DOWN));
        assert_eq!(at(&mac_base, "F3"), Some(MISSION_CONTROL));
        assert_eq!(
            at(&mac_base, "F12"),
            Some(Action::Consumer(ConsumerCode::VOLUME_UP))
        );
        assert_eq!(at(&mac_fn, "F5"), Some(Action::Key(0x3e)));
        assert_eq!(at(&mac_fn, "F12"), Some(Action::Key(0x45)));
        assert_eq!(changed_keys(&mac_base, Layer::Base), 12);
        assert_eq!(without_mac_function_row(&mac_base, &mac_fn), (base, fn_layer));
    }

    #[test]
    fn the_right_alt_stays_an_option_key_for_polish_letters() {
        let mac = with_mac_layout(&factory_base());
        let right_alt = key_by_id("AltRight").map(|k| k.slot).and_then(|s| mac.action(s));
        assert_eq!(right_alt, Some(Action::Key(0xe6)));
    }
}
