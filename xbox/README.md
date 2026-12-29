# SUVAT for Xbox

- `app/`: the Xbox app (Rust). Opens the game full screen, reads the controller, recovers if the engine crashes. `cargo build --release`
- `web/xbox.js`: joins the game to the app
- `pack.py`: makes and signs `SUVAT.msix`. Needs the built game in `../out` (`npm run build`) and Microsoft's WebView2 package unzipped in `dl/wv2`
- `mock/`: a stand-in console for testing the app under Wine. Copy `app/vendor` and `app/src/bindings.rs` into it first
- `../suvat-build/`: makes the game itself from LibreCorsa's code

GNU AGPL v3 or later. Based on LibreCorsa by Alp Yalay and contributors, which hasn't approved or sponsored this version.
