# SUVAT for Xbox

- `app/`: the Xbox app (Rust). Opens the game full screen, reads the controller, recovers if the engine crashes. `cargo build --release`
- `web/xbox.js`: joins the game to the app
- `pack.py`: makes and signs `SUVAT.msix`. Needs the built game in `../out` (`npm run build`) and Microsoft's WebView2 package unzipped in `dl/wv2`
- `mock/`: a stand-in console for testing the app under Wine. Copy `app/vendor` and `app/src/bindings.rs` into it first
- `../suvat-build/`: makes the game itself from LibreCorsa's code

## What the console insists on

Break one of these and the app installs, then drops straight back to Dev Home without a word. `pack.py` refuses to build if the first two are broken.

1. The app may only ask for system files in `console-files.txt`. `kernel32.dll` and `combase.dll` aren't on it, so `reroute.py` points Microsoft's Rust crates at the ones that are
2. It must be marked as an Xbox-ready app, for system version 6.2 to 10.0
3. The first thread has to be marked multi-threaded before `CoreApplication.Run`
4. There are no desktop windows: the page is drawn into a layer (`CoreWebView2CompositionController`)

If a start fails, the app says so on the TV, and keeps its notes in `LocalState\steps.txt`.

GNU AGPL v3 or later. Based on LibreCorsa by Alp Yalay and contributors, which hasn't approved or sponsored this version.
