# Playing Blood & Birthright

You are Lord Edric Vale. Your father is dead, the house is yours, and the town's wardenship belongs to whoever wins four
of seven votes at noon on 17 October 1462.

## Starting

- **Phone, Chrome:** open the address the web package is served from, turn the phone on its side and choose
  *Play full screen*. After the first load it also plays offline, and Chrome's menu can add it to the home screen.
  It draws with WebGPU and falls back to WebGL2.
- **Linux:** unpack and run `./blood-and-birthright`. Needs a Vulkan driver.
- **Windows:** unpack and run `blood-and-birthright.exe`. Needs a Vulkan or DirectX 12 driver.
- **Serving the web package:** any static file server works, for example `python3 -m http.server -d web 8000`.
  Phones need `https`, except for `localhost`.

Keep the `assets` folder beside the program.

## Controls

| | Touch | Keyboard and mouse |
| --- | --- | --- |
| Walk | left thumb, anywhere on the left half | W A S D, Shift to run |
| Look | right thumb, anywhere on the right half | click the street, then move the mouse |
| Act on the person or thing before you | tap the card | E, and F for the second choice |
| Errands: people, travel, wait, things, affairs | tap Errands | Q |
| Dynasty, council, estates | tap Dynasty | Tab |
| Journal | tap Journal | J |
| Map | tap the round map | M |
| Choose in a list | tap | arrows and Enter, or the mouse |
| Back, or the menu | tap Leave or Menu | Esc |

Text size, stick size, left-handed layout, sensitivity, sound and captions are in the menu under Settings.

## Saves

The game saves by itself after decisions and when it is hidden or closed, and by hand from the menu. In the browser, saves
stay in that browser: clearing the site's data removes them.
