# Using Eclipse

Eclipse sets up a Dark Project keyboard over its USB cable. Everything you change is stored on the keyboard at once and keeps working on any computer, with or without Eclipse.

## Installing

Download `Eclipse-<version>.dmg` from the project's GitHub Releases, open it and drag Eclipse to Applications. It runs on macOS 13 or later, on Apple silicon and Intel Macs. Open it from Applications; the first time, macOS asks whether to open an app downloaded from the internet.

## Which keyboards it writes to

Eclipse recognises the Dark Project keyboards that the vendor's own panel drives: Onionite, Violet, Midnight, Daylight, Bushido, Celestial, Delta and Fuji. The header shows the name of the one you plugged in.

So far Eclipse has been tried only on the Onionite V2. With any other model it reads and shows everything but changes nothing on the keyboard, and a yellow box says so. It does not switch Profiles on such a keyboard either. It cannot draw ISO keyboards yet, so the Keys tab shows no picture for them.

## Keys

Open the **Keys** tab and click a key on the picture. The panel below lists what it can do, grouped as Modifiers, Letters & symbols, Navigation, F-keys, Media, Mouse and Special; click one and the keyboard has it a moment later. The header says **Saved on the keyboard** once the keyboard has confirmed the change.

A purple dot marks a key that differs from the factory layout. **Reset** puts the selected key back.

The picture names modifiers the way the Profile's computer does: Win and Alt on a Profile marked **Windows**, ⌘ Cmd and ⌥ Opt on one marked **Mac**. A Profile with no mark uses the names of the computer Eclipse runs on.

**Fn layer** shows what each key does while you hold Fn, the key with the Dark Project logo right of the right Alt.

The three profile buttons choose which Profile you are editing. The one with **●** is the one the keyboard uses now; **Use on keyboard** switches to the one you are editing.

## Typing Polish letters on a Mac

1. Leave the keyboard's own Mac mode off: press Fn + W once. (Fn + M turns it on, and it moves Command onto the right Alt, which breaks Polish letters.)
2. In **Profiles**, mark one Profile as **Mac** and press **Apply Mac layout** on it. Command now sits next to the space bar and Option outside it, as on a Mac keyboard. The right Alt stays Option, so with the macOS **Polski** input source it types `ą ć ę ł ń ó ś ź ż` the same way AltGr does on Windows.
3. Mark another Profile as **Windows** and leave its keys alone.

**Undo Mac layout** puts the two keys back.

## Switching between computers

The keyboard remembers which Profile it uses when you plug it into another computer. Turn on **Switch profile when the keyboard connects** in **Profiles** and Eclipse selects this computer's Profile whenever the keyboard appears, for example the Mac Profile when you plug it into the Mac. Turn on **Open at login** so that happens without opening the window.

On a computer without Eclipse, switch Profiles from the keyboard: give a key on the Fn layer the **Next profile** action (Keys tab, Fn layer, Special).

The menu bar icon lists the Profiles and switches between them without opening the window.

## Lighting

**Lighting** sets the effect, brightness, speed, direction and colour of the Profile you are editing. Each Profile keeps its own lighting. **Rainbow** cycles through all colours; turn it off to pick one.

When a Profile uses the **Per key** effect, the Lighting tab reads its key colours from the keyboard and tints each key on the picture in its colour. A key with no colour stays grey. Eclipse cannot change these colours yet, so set them in the vendor's panel. If the keyboard does not answer, the picture stays grey and a line above it says so.

## Live test

The **Live test** box on the Keys tab lists each key you press while the window is in front: the character this computer typed, the key's name and the modifiers held. The key lights up on the picture while you hold it. Use it to check a remap or a Polish letter without opening another program.

## Restoring the factory layout

**Restore factory keys** in **Profiles** resets both layers of one Profile. Lighting is not touched. The first time Eclipse meets your keyboard it saves a copy of everything on it; the Profiles tab shows the folder.
