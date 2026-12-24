# Membrane Map

An interactive, roadmap-style mind map of membrane science. It covers ten fields, 103 discoveries from 1748 to 2026, landmark explanations and the newest breakthroughs. The page is written in **Rust** and compiled to **WebAssembly** with wasm-bindgen and web-sys, and uses no JS framework.

Live: https://mohammedmahram.blog/membrane-map/

## Layout
- `src/data.rs`: all the content (fields, key numbers, discoveries, sources)
- `src/map.rs`: the roadmap and its SVG connectors
- `src/drawer.rs`: the detail panel and `#id` deep links
- `src/app.rs`: state, search and filters
- `src/highlights.rs`: landmark and recent-breakthrough cards
- `src/timeline.rs`: the timeline view (swimlanes on desktop, a list on phones)
- `src/pores.rs`: the pore-size chart
- `src/glossary.rs`: the A–Z glossary
- `src/diagrams.rs`: one schematic per field, drawn for this site
- `src/sheet.rs`: swipe-to-dismiss for the phone bottom sheet
- `src/photos.rs`: Wikimedia Commons photo credits (`docs/img/`)
- `docs/`: the static site (`index.html`, `css/map.css`, and the built `pkg/`)

## Build
Needs Rust with the `wasm32-unknown-unknown` target and wasm-pack.

```sh
./build.sh        # or: powershell ./build.ps1
python -m http.server 8840 --directory docs
```

## Deploy
GitHub Pages serves `docs/` from the `main` branch as-is, so commit the rebuilt `docs/pkg/` with any Rust change.

Made by Mohammed Anwar Mahram.
