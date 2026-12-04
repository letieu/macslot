# MacSlot

Keyboard slots for macOS windows — press `⌥` + a digit to jump to a window, like
i3/sway workspaces, but for apps you already have open.

- `⌥1` … `⌥9`, `⌥0` — focus the windows assigned to that slot.
- One window in the slot → it comes to the front.
- Several → a small overlay lists them; press the digit again to cycle, and it
  focuses whatever is selected when you let go of `⌥`. It closes itself after 5s.
- A slot can also hold `*` ("everything no slot claims"), so one key can flip
  between "my two browsers" and "all the rest".
- Empty slot → it launches the first app assigned to it.
- Menu bar item → settings window with a pull-down per slot, plus an app picker.

Config lives at `~/Library/Application Support/macslot/config.json` (written by
the settings window; the first run creates an example config).

## Requirements

macOS 11+, Rust (edition 2024, so a recent stable toolchain).

MacSlot needs the **Accessibility** permission (System Settings → Privacy &
Security → Accessibility) to move and list windows. It asks on first launch.

## Build and run

```sh
./bundle.sh
open ~/Applications/MacSlot.app
```

`bundle.sh` builds the release binary, wraps it in a `.app` at
`~/Applications/MacSlot.app`, and ad-hoc signs it so the permission grant sticks
to the bundle id. Logs go to `/tmp/macslot.log` if you start it with
`open --stdout /tmp/macslot.log --stderr /tmp/macslot.log ~/Applications/MacSlot.app`.

For development, `cargo run` works but the permission attaches to the terminal
running it.

## Layout

```
src/main.rs        event loop, permission check
src/app.rs         hotkeys, slot dispatch, picker lifecycle
src/trigger.rs     which windows a slot resolves to
src/picker.rs      picker selection state
src/config.rs      config file, slots, tests
src/macos/         AppKit glue: windows, apps, overlay UI, settings, keys
```

## License

MIT.
