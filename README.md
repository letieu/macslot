# MacSlot

press `⌥` + 0..9 to jump to an application. Show a window picker if an App have multiple window opened.

<img width="406" height="173" alt="Screenshot 2026-12-04 at 16 38 29" src="https://github.com/user-attachments/assets/482eef1e-3f0a-4b62-891d-27d35076f0b1" />

## Requirements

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

## TODO
- map to asdf too. or even dynamic
- register only the key have in config

## License

MIT.
