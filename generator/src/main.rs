use serde::Deserialize;
use std::fs;
use std::path::Path;

#[derive(Deserialize)]
struct Portfolio {
    images: Vec<ImageEntry>,
}

#[derive(Deserialize)]
struct ImageEntry {
    filename: String,
    slug: String,
    camera: String,
    settings: String,
    year: String,
    medium: String,
    frame: String,
    mat_color: String,
    accent_color: String,
}

fn main() {
    let base = Path::new("..");
    let toml_str =
        fs::read_to_string(base.join("portfolio.toml")).expect("Failed to read portfolio.toml");
    let portfolio: Portfolio = toml::from_str(&toml_str).expect("Failed to parse portfolio.toml");

    let dist = base.join("docs");
    let dist_images = dist.join("images");
    fs::create_dir_all(&dist_images).expect("Failed to create dist/images");

    // Build a map of normalized filename -> actual filesystem path
    let mut fs_names: std::collections::HashMap<String, std::path::PathBuf> =
        std::collections::HashMap::new();
    if let Ok(entries) = fs::read_dir(base) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let normalized = normalize_spaces(&name);
            fs_names.insert(normalized, entry.path());
        }
    }

    // Copy images with clean names (no resize — preserve full quality)
    for img in &portfolio.images {
        let normalized_want = normalize_spaces(&img.filename);
        let dst = dist_images.join(format!("{}.jpg", img.slug));

        if let Some(actual_path) = fs_names.get(&normalized_want) {
            fs::copy(actual_path, &dst).unwrap_or_else(|e| {
                eprintln!("Warning: could not copy {}: {}", img.filename, e);
                0
            });
            println!("Copied {} -> {}", img.filename, dst.display());
        } else {
            eprintln!("Missing: {}", img.filename);
        }
    }

    let html = generate_html(&portfolio);
    fs::write(dist.join("index.html"), &html).expect("Failed to write index.html");
    println!("\nGenerated docs/index.html ({} bytes)", html.len());
}

/// Normalize Unicode whitespace variants (U+202F narrow no-break space, etc.) to ASCII space.
fn normalize_spaces(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_whitespace() { ' ' } else { c })
        .collect()
}

/// Compute text color from mat hex using WCAG relative luminance.
/// Returns dark brown for light mats, warm cream for dark mats.
fn text_color_for_mat(hex: &str) -> &'static str {
    let hex = hex.trim_start_matches('#');
    if hex.len() < 6 {
        return "#f0ece4";
    }
    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0) as f64 / 255.0;
    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0) as f64 / 255.0;
    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0) as f64 / 255.0;

    // Linearize sRGB
    let linearize = |c: f64| -> f64 {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let luminance = 0.2126 * linearize(r) + 0.7152 * linearize(g) + 0.0722 * linearize(b);

    if luminance > 0.18 {
        "#2a1810" // warm dark brown on light mats
    } else {
        "#f0ece4" // warm cream on dark mats
    }
}

fn generate_html(portfolio: &Portfolio) -> String {
    let mut sections = String::new();

    for img in &portfolio.images {
        let medium_dot = if img.medium == "film" {
            r#"<span class="dot film" title="Film"></span>"#
        } else {
            r#"<span class="dot digital" title="Digital / RAW"></span>"#
        };

        let settings_html = if img.settings.is_empty() {
            String::new()
        } else {
            format!(r#"<span class="settings">{}</span>"#, img.settings)
        };

        let corner_svg = corner_ornaments(&img.frame, &img.accent_color);
        let text_color = text_color_for_mat(&img.mat_color);

        sections.push_str(&format!(
            r##"
    <section class="slide" style="--mat: {mat}; --accent: {accent}; --text-color: {text};">
      <div class="frame frame--{frame}">
        <div class="mount">
          {corners}
          <img src="images/{slug}.jpg" loading="lazy" alt="{camera} {year}">
        </div>
        <div class="caption">
          {dot}
          <span class="camera">{camera}</span>
          {settings}
          <span class="year">{year}</span>
        </div>
      </div>
    </section>"##,
            mat = img.mat_color,
            accent = img.accent_color,
            text = text_color,
            frame = img.frame,
            corners = corner_svg,
            slug = img.slug,
            camera = img.camera,
            year = img.year,
            dot = medium_dot,
            settings = settings_html,
        ));
    }

    format!(
        r####"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>2018 — 2026</title>
<style>
{css}
</style>
</head>
<body>

  <section class="slide title-slide">
    <div class="cartouche">
      <svg class="corner cartouche-corner tl" width="40" height="40" viewBox="0 0 40 40"><path d="M2,38 C2,18 8,8 18,4 C24,2 32,2 38,2" fill="none" stroke="#c9a961" stroke-width="1"/><path d="M8,32 C10,22 16,14 22,10" fill="none" stroke="#c9a961" stroke-width="0.7"/></svg>
      <svg class="corner cartouche-corner tr" width="40" height="40" viewBox="0 0 40 40"><path d="M2,2 C8,2 16,2 22,4 C32,8 38,18 38,38" fill="none" stroke="#c9a961" stroke-width="1"/><path d="M18,10 C24,14 30,22 32,32" fill="none" stroke="#c9a961" stroke-width="0.7"/></svg>
      <svg class="corner cartouche-corner bl" width="40" height="40" viewBox="0 0 40 40"><path d="M38,38 C32,38 24,38 18,36 C8,32 2,22 2,2" fill="none" stroke="#c9a961" stroke-width="1"/><path d="M32,32 C30,22 24,14 18,10" fill="none" stroke="#c9a961" stroke-width="0.7"/></svg>
      <svg class="corner cartouche-corner br" width="40" height="40" viewBox="0 0 40 40"><path d="M38,2 C38,18 32,28 22,36 C16,38 8,38 2,38" fill="none" stroke="#c9a961" stroke-width="1"/><path d="M32,8 C30,18 24,26 18,30" fill="none" stroke="#c9a961" stroke-width="0.7"/></svg>
      <h1>2018 &mdash; 2026</h1>
    </div>
    <div class="scroll-indicator">
      <div class="scroll-line"></div>
    </div>
  </section>

  {sections}

  <section class="slide closing-slide">
    <div class="closing-content">
      <div class="ornamental-rule">
        <svg width="200" height="20" viewBox="0 0 200 20">
          <line x1="0" y1="10" x2="80" y2="10" stroke="#c9a961" stroke-width="0.5"/>
          <circle cx="90" cy="10" r="2" fill="none" stroke="#c9a961" stroke-width="0.5"/>
          <circle cx="100" cy="10" r="3" fill="none" stroke="#c9a961" stroke-width="0.7"/>
          <circle cx="110" cy="10" r="2" fill="none" stroke="#c9a961" stroke-width="0.5"/>
          <line x1="120" y1="10" x2="200" y2="10" stroke="#c9a961" stroke-width="0.5"/>
        </svg>
      </div>
      <p class="shot-on">Shot on</p>
      <p class="camera-list">Canon AE-1 &middot; Fujifilm X100F &middot; Yashica 120mm &middot; Fujifilm X-H1 &middot; Nikon Coolpix S3300 &middot; Leica Q2 Monochrom &middot; Fujifilm FinePix XP50 &middot; iPhone 17 Pro &middot; Voigtlander Bessa R3M &middot; Pentax 17 &middot; Nikon ZR</p>
      <p class="film-stocks">Ilford Delta 100 &middot; Kodak Ektar 100 &middot; Ilford Ortho 80 &middot; Harman Phoenix 200</p>
      <div class="ornamental-rule" style="margin-top: 40px;">
        <svg width="200" height="20" viewBox="0 0 200 20">
          <line x1="0" y1="10" x2="80" y2="10" stroke="#c9a961" stroke-width="0.5"/>
          <circle cx="90" cy="10" r="2" fill="none" stroke="#c9a961" stroke-width="0.5"/>
          <circle cx="100" cy="10" r="3" fill="none" stroke="#c9a961" stroke-width="0.7"/>
          <circle cx="110" cy="10" r="2" fill="none" stroke="#c9a961" stroke-width="0.5"/>
          <line x1="120" y1="10" x2="200" y2="10" stroke="#c9a961" stroke-width="0.5"/>
        </svg>
      </div>
      <div class="contact">
        <a href="https://github.com/EduardoPava11" target="_blank">github.com/EduardoPava11</a>
      </div>
    </div>
  </section>

<script>
{js}
</script>
</body>
</html>"####,
        css = CSS,
        sections = sections,
        js = JS,
    )
}

/// Generate per-image SVG corner ornaments.
/// Only gallery/documentary images get SVG corners; most are CSS-only.
fn corner_ornaments(frame: &str, accent: &str) -> String {
    match frame {
        // Crop marks: #01 (architect), #07 (gallery), #14 (museum), #18 (documentary)
        "01" | "07" | "14" | "18" => format!(
            r##"<svg class="corner tl" width="16" height="16" viewBox="0 0 16 16"><path d="M0,12 L0,0 L12,0" fill="none" stroke="{a}" stroke-width="1"/></svg>
<svg class="corner tr" width="16" height="16" viewBox="0 0 16 16"><path d="M4,0 L16,0 L16,12" fill="none" stroke="{a}" stroke-width="1"/></svg>
<svg class="corner bl" width="16" height="16" viewBox="0 0 16 16"><path d="M0,4 L0,16 L12,16" fill="none" stroke="{a}" stroke-width="1"/></svg>
<svg class="corner br" width="16" height="16" viewBox="0 0 16 16"><path d="M4,16 L16,16 L16,4" fill="none" stroke="{a}" stroke-width="1"/></svg>"##,
            a = accent
        ),

        // Circles: #03 (bus mirror — echo circular subject)
        "03" => format!(
            r##"<svg class="corner tl" width="10" height="10" viewBox="0 0 10 10"><circle cx="5" cy="5" r="3.5" fill="none" stroke="{a}" stroke-width="1"/></svg>
<svg class="corner tr" width="10" height="10" viewBox="0 0 10 10"><circle cx="5" cy="5" r="3.5" fill="none" stroke="{a}" stroke-width="1"/></svg>
<svg class="corner bl" width="10" height="10" viewBox="0 0 10 10"><circle cx="5" cy="5" r="3.5" fill="none" stroke="{a}" stroke-width="1"/></svg>
<svg class="corner br" width="10" height="10" viewBox="0 0 10 10"><circle cx="5" cy="5" r="3.5" fill="none" stroke="{a}" stroke-width="1"/></svg>"##,
            a = accent
        ),

        // Square dots: #08 (Swiss design — grid markers)
        "08" => format!(
            r##"<svg class="corner tl" width="6" height="6" viewBox="0 0 6 6"><rect x="1" y="1" width="4" height="4" fill="{a}"/></svg>
<svg class="corner tr" width="6" height="6" viewBox="0 0 6 6"><rect x="1" y="1" width="4" height="4" fill="{a}"/></svg>
<svg class="corner bl" width="6" height="6" viewBox="0 0 6 6"><rect x="1" y="1" width="4" height="4" fill="{a}"/></svg>
<svg class="corner br" width="6" height="6" viewBox="0 0 6 6"><rect x="1" y="1" width="4" height="4" fill="{a}"/></svg>"##,
            a = accent
        ),

        // All other images: pure CSS frame, no SVG corners
        _ => String::new(),
    }
}

const CSS: &str = r##"
* { margin: 0; padding: 0; box-sizing: border-box; }
html { scroll-snap-type: y mandatory; scroll-behavior: smooth; }
body {
  background: #0a0a0a;
  color: #f5f5f7;
  font-family: Georgia, 'Times New Roman', 'Palatino Linotype', serif;
  -webkit-font-smoothing: antialiased;
  overflow-x: hidden;
}

.slide {
  scroll-snap-align: start;
  min-height: 100vh;
  display: flex;
  flex-direction: column;
  justify-content: center;
  align-items: center;
  padding: 40px;
  background: var(--mat, #0a0a0a);
  transition: background-color 0.6s ease;
  position: relative;
}

.frame {
  position: relative;
  max-width: 85vw;
  max-height: 80vh;
  opacity: 0;
  transform: translateY(20px) scale(0.98);
  transition: opacity 0.8s ease 0.4s, transform 0.8s ease 0.4s;
}
.frame.visible { opacity: 1; transform: translateY(0) scale(1); }

.mount { position: relative; line-height: 0; overflow: visible; }
.mount img {
  max-width: 80vw;
  max-height: 70vh;
  width: auto;
  height: auto;
  display: block;
}

/* Corner SVG positioning — well outside the image border */
.corner { position: absolute; pointer-events: none; z-index: 2; opacity: 0.7; }
.corner.tl { top: -24px; left: -24px; }
.corner.tr { top: -24px; right: -24px; }
.corner.bl { bottom: -24px; left: -24px; }
.corner.br { bottom: -24px; right: -24px; }

.caption {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 12px;
  margin-top: 16px;
  font-size: 0.75rem;
  letter-spacing: 0.08em;
  color: var(--text-color, #f0ece4);
  opacity: 0;
  transform: translateY(10px);
  transition: opacity 0.6s ease 1.0s, transform 0.6s ease 1.0s;
}
.frame.visible .caption { opacity: 0.8; transform: translateY(0); }

.caption .camera { font-variant: small-caps; letter-spacing: 0.12em; }
.caption .settings { font-style: italic; font-size: 0.7rem; opacity: 0.8; }
.caption .year { opacity: 0.6; }

.dot { width: 7px; height: 7px; border-radius: 50%; display: inline-block; flex-shrink: 0; }
.dot.digital { background: #c0392b; }
.dot.film { background: #2980b9; }

/* ═══════════════════════════════════════════════════════
   23 INDIVIDUAL FRAME DESIGNS — "Form Follows Function"
   ═══════════════════════════════════════════════════════ */

/* #01 — Canon AE-1 bridge B&W: ARCHITECT'S DRAWING
   Hairline precision, double rule, crop mark corners */
.frame--01 .mount {
  border: 1px solid var(--accent);
  outline: 1px solid var(--accent);
  outline-offset: 5px;
}

/* #02 — X100F chrome spheres: METALLIC GRADIENT
   Diagonal gradient border echoing reflective surfaces */
.frame--02 .mount {
  border: 4px solid var(--accent);
  border-image: linear-gradient(135deg, var(--accent), rgba(184,150,11,0.25), var(--accent)) 1;
  box-shadow: 0 4px 16px rgba(0,0,0,0.4);
}

/* #03 — X100F bus mirror golden hour: WARM GLOW + CIRCLES
   Radial warmth extending golden hour, circle corners */
.frame--03 .mount {
  border: 3px solid var(--accent);
  box-shadow: 0 0 24px rgba(192,120,64,0.25), 0 0 48px rgba(192,120,64,0.1);
}
.frame--03 .corner.tl { top: -20px; left: -20px; }
.frame--03 .corner.tr { top: -20px; right: -20px; }
.frame--03 .corner.bl { bottom: -20px; left: -20px; }
.frame--03 .corner.br { bottom: -20px; right: -20px; }

/* #04 — Yashica blossoms: WHISPER FRAME
   Near-invisible, maximum breathing room for pink/blue */
.frame--04 .mount {
  border: 1px solid var(--accent);
  box-shadow: 0 1px 4px rgba(0,0,0,0.08);
}

/* #05 — X-H1 cat B&W: DARKNESS IS THE FRAME
   Near-invisible boundary, darkness extends infinitely */
.frame--05 .mount {
  border: 1px solid rgba(255,255,255,0.06);
  box-shadow: inset 0 0 20px rgba(0,0,0,0.3);
}

/* #06 — X-H1 campfire: RADIATING WARMTH
   Fire glow bleeds outward beyond the image */
.frame--06 .mount {
  border: 4px solid var(--accent);
  box-shadow: 0 0 30px rgba(192,104,40,0.3), 0 0 60px rgba(192,104,40,0.12);
}

/* #07 — Coolpix mirror self-portrait: GALLERY PRINT
   Classic museum mounting, double rule, crop marks */
.frame--07 .mount {
  border: 2px solid var(--accent);
  outline: 1px solid var(--accent);
  outline-offset: 6px;
  box-shadow: 0 2px 8px rgba(0,0,0,0.12);
}

/* #08 — Q2 Mono snow portrait: SWISS DESIGN
   Cold precision, hairline rule, Swiss grid dot corners */
.frame--08 .mount {
  border: 2px solid var(--accent);
  outline: 1px solid var(--accent);
  outline-offset: 4px;
  box-shadow: 0 1px 6px rgba(0,0,0,0.1);
}
.frame--08 .corner.tl { top: -16px; left: -16px; }
.frame--08 .corner.tr { top: -16px; right: -16px; }
.frame--08 .corner.bl { bottom: -16px; left: -16px; }
.frame--08 .corner.br { bottom: -16px; right: -16px; }

/* #09 — FinePix storm clouds: THUNDERWEIGHT
   Heavy frame anchoring dramatic sky, deep shadow */
.frame--09 .mount {
  border: 5px solid var(--accent);
  box-shadow: 0 6px 20px rgba(0,0,0,0.4), 0 2px 6px rgba(0,0,0,0.2);
}

/* #10 — Q2 Mono tree canopy: RECEDING FRAME
   Quiet, let organic branch patterns be the ornament */
.frame--10 .mount {
  border: 2px solid var(--accent);
  box-shadow: 0 2px 10px rgba(0,0,0,0.2);
}

/* #11 — iPhone 17 Pro sunset machinery: STEEL BEAM
   Thick, solid, industrial like structural steel */
.frame--11 .mount {
  border: 6px solid var(--accent);
  box-shadow: 0 4px 16px rgba(0,0,0,0.35);
}

/* #12 — iPhone 17 Pro cat engine: STRAIGHTFORWARD
   Honest, direct, not decorative — candid moment */
.frame--12 .mount {
  border: 3px solid var(--accent);
  box-shadow: 0 3px 10px rgba(0,0,0,0.25);
}

/* #13 — iPhone 17 Pro ducks water: LIQUID LIGHT
   Soft diffuse glow like light reflecting off water */
.frame--13 .mount {
  border: 3px solid var(--accent);
  box-shadow: 0 0 16px rgba(42,80,112,0.15), 0 0 32px rgba(42,80,112,0.06);
}

/* #14 — Bessa R3M woman + dogs: MUSEUM PRINT
   Double-rule classic gallery, crop mark corners */
.frame--14 .mount {
  border: 2px solid var(--accent);
  outline: 1px solid var(--accent);
  outline-offset: 6px;
  box-shadow: 0 2px 8px rgba(0,0,0,0.15);
}

/* #15 — Pentax 17 Phoenix silhouette: HALATION BLEED
   Film halation character extends beyond the frame */
.frame--15 .mount {
  border: 3px solid var(--accent);
  box-shadow: 0 0 30px rgba(200,128,48,0.35), 0 0 60px rgba(200,128,48,0.15);
}

/* #16 — Pentax 17 Ektar cyclist: BOLD PRESENCE
   Thick energetic frame matching the subject's energy */
.frame--16 .mount {
  border: 5px solid var(--accent);
  box-shadow: 0 4px 14px rgba(0,0,0,0.3);
}

/* #17 — Pentax 17 Ortho birch forest: NATURE ILLUSTRATION
   Thin, delicate double rule, like a botanical print */
.frame--17 .mount {
  border: 1px solid var(--accent);
  outline: 1px solid var(--accent);
  outline-offset: 4px;
  box-shadow: 0 1px 3px rgba(0,0,0,0.06);
}

/* #18 — Nikon ZR Edmonton marker: PROOF SHEET
   Documentary border with crop mark corners */
.frame--18 .mount {
  border: 3px solid var(--accent);
  box-shadow: 0 3px 10px rgba(0,0,0,0.2);
}

/* #19 — Nikon ZR red forest: CONTAINED FIRE
   Red glow barely escaping dark frame */
.frame--19 .mount {
  border: 5px solid var(--accent);
  box-shadow: 0 0 24px rgba(160,48,32,0.3), 0 0 50px rgba(160,48,32,0.12);
}

/* #20 — Yashica 6×6 LRT bridge: STACKED DECKS
   Heavy top and bottom rules echoing the two bridge decks */
.frame--20 .mount {
  border: 2px solid var(--accent);
  border-top-width: 6px;
  border-bottom-width: 6px;
  box-shadow: 0 3px 10px rgba(0,0,0,0.15);
}

/* #21 — Yashica 6×6 ATCO snow fence: PICKET RHYTHM
   Dashed rule echoing the irregular wooden slats */
.frame--21 .mount {
  border: 3px dashed var(--accent);
  box-shadow: 0 2px 8px rgba(0,0,0,0.15);
}

/* #22 — Pentax 17 pylon through fence: WIRE TENSION
   Hairline double rule pulled taut like transmission lines */
.frame--22 .mount {
  border: 1px solid var(--accent);
  outline: 1px solid var(--accent);
  outline-offset: 8px;
  box-shadow: 0 1px 4px rgba(0,0,0,0.3);
}

/* #23 — Pentax 17 apple in gravel: FOUND OBJECT
   Specimen-card mount, small and centered like the subject */
.frame--23 .mount {
  border: 4px solid var(--accent);
  box-shadow: 0 4px 12px rgba(0,0,0,0.2);
}

/* ═══════════════════════════════════════════════
   TITLE SLIDE
   ═══════════════════════════════════════════════ */
.title-slide { background: #0a0a0a; }
.cartouche {
  position: relative;
  padding: 40px 80px;
  border: 1px solid #c9a96140;
}
.cartouche::after {
  content: '';
  position: absolute;
  top: 4px; left: 4px; right: 4px; bottom: 4px;
  border: 1px solid #c9a96125;
  pointer-events: none;
}
.cartouche h1 {
  font-size: clamp(2rem, 5vw, 4rem);
  font-weight: 300;
  letter-spacing: 0.3em;
  color: #f5f5f7;
  text-align: center;
}
.cartouche-corner { position: absolute; }
.cartouche-corner.tl { top: -12px; left: -12px; }
.cartouche-corner.tr { top: -12px; right: -12px; }
.cartouche-corner.bl { bottom: -12px; left: -12px; }
.cartouche-corner.br { bottom: -12px; right: -12px; }

.scroll-indicator {
  position: absolute;
  bottom: 40px;
  left: 50%;
  transform: translateX(-50%);
}
.scroll-line {
  width: 1px;
  height: 0;
  background: #c9a961;
  animation: growLine 2s ease-in-out infinite;
}
@keyframes growLine {
  0% { height: 0; opacity: 0; }
  50% { height: 40px; opacity: 1; }
  100% { height: 60px; opacity: 0; }
}

/* ═══════════════════════════════════════════════
   CLOSING SLIDE
   ═══════════════════════════════════════════════ */
.closing-slide { background: #0a0a0a; }
.closing-content { text-align: center; max-width: 600px; }
.ornamental-rule { display: flex; justify-content: center; margin-bottom: 32px; }
.shot-on {
  font-variant: small-caps;
  letter-spacing: 0.2em;
  font-size: 0.85rem;
  color: #c9a961;
  margin-bottom: 16px;
}
.camera-list { font-size: 0.8rem; color: #86868b; line-height: 1.8; margin-bottom: 12px; }
.film-stocks { font-style: italic; font-size: 0.75rem; color: #666; margin-bottom: 24px; }
.contact { margin-top: 24px; }
.contact a {
  color: #c9a961;
  text-decoration: none;
  font-size: 0.8rem;
  letter-spacing: 0.05em;
  border-bottom: 1px solid #c9a96140;
  padding-bottom: 2px;
  transition: border-color 0.3s;
}
.contact a:hover { border-color: #c9a961; }

@media (max-width: 768px) {
  .slide { padding: 20px; }
  .mount img { max-width: 92vw; max-height: 65vh; }
  .frame { max-width: 95vw; }
  .cartouche { padding: 24px 40px; }
  .caption { font-size: 0.65rem; gap: 8px; }
}
"##;

const JS: &str = r##"
const observer = new IntersectionObserver((entries) => {
  entries.forEach(entry => {
    if (entry.isIntersecting) {
      entry.target.classList.add('visible');
    }
  });
}, { threshold: 0.15, rootMargin: '0px 0px -10% 0px' });

document.querySelectorAll('.frame').forEach(frame => observer.observe(frame));
"##;
