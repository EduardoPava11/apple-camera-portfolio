# 2018 — 2026

**Daniel's photography portfolio.**

**Live site: [eduardopava11.github.io/apple-camera-portfolio](https://eduardopava11.github.io/apple-camera-portfolio/)**

23 photographs across 11 cameras, film and digital, 2018 to 2026. Shot in Edmonton and elsewhere on everything from a Yashica 120 medium-format TLR and a Pentax 17 half-frame to a Leica Q2 Monochrom and an iPhone 17 Pro.

## Cameras

Canon AE-1 · Fujifilm X100F · Yashica 120mm · Fujifilm X-H1 · Nikon Coolpix S3300 · Leica Q2 Monochrom · Fujifilm FinePix XP50 · iPhone 17 Pro · Voigtlander Bessa R3M · Pentax 17 · Nikon ZR

Film stocks: Ilford Delta 100 · Kodak Ektar 100 · Ilford Ortho 80 · Harman Phoenix 200

## How the site is built

A small Rust static site generator (`generator/`) reads `portfolio.toml` and produces the finished site in `docs/`, which GitHub Pages serves directly. No JavaScript frameworks, no build pipeline beyond `cargo run`.

Each photograph gets:

- one `[[images]]` entry in `portfolio.toml` (camera, settings, year, medium)
- a mat color and accent color derived from analysis of the photograph itself
- an individual CSS frame design in `generator/src/main.rs`, in the spirit of form follows function: the frame treatment echoes something in the image (halation bleed for a Phoenix 200 silhouette, stacked rules for a two-deck bridge, a dashed picket rhythm for a snow fence)

## Adding a photograph

1. Drop the image file in the repo root
2. Add an `[[images]]` entry to `portfolio.toml` with the next slug number
3. Add a matching `.frame--NN` CSS block in `generator/src/main.rs`
4. Rebuild:

```sh
cd generator
cargo run --release
```

The generator copies the image to `docs/images/<slug>.jpg` with a clean name and regenerates `docs/index.html`.
