Reference evidence for the Windows Calculator visual slices
==========================================================

Provenance cleanup
------------------
Non-MIT Microsoft Store listing media (Programmer, Date Calculation,
Scientific and Graphing product screenshots) and their derived client crops
were removed from docs/reference/windows/ for provenance cleanliness: they
were not MIT-licensed and the previous "authorized" provenance claim could not
be verified. No Store-derived files, hashes, crop metadata, metrics or
thresholds remain. There is no genuine retained visual reference for Graphing
mode or dark Scientific mode (and Date Calculation has no genuine retained
reference either), so those comparisons are unavailable; the independent
deterministic captures under docs/reference/captures/ remain regression-gated
for every mode in light and dark.

Genuine Windows Calculator references
-------------------------------------
Retained reference screenshots are stored in docs/reference/windows/ with
full source URLs, licenses and hashes in docs/reference/windows/PROVENANCE.txt.
All retained references are MIT-licensed:

Standard mode
- windows11-standard-light.png: Wikimedia Commons, Windows 11 Calculator in
  light mode (322x502), Microsoft Corporation, MIT.
- windows11-standard-dark.png: Wikimedia Commons, Calculator on Windows 11
  (2) (322x534), Microsoft Corporation, MIT.
- microsoft-calculator-official-dark.png: official microsoft/calculator
  GitHub screenshot (987x1360), Microsoft Corporation, MIT.

Programmer mode
- windows11-programmer-wikimedia.png: Wikimedia Commons, Windows 11
  Calculator "Programmierer" programmer mode, dark theme, full-screen
  capture (7680x4081), Microsoft Corporation / PantheraLeo1359531, MIT.
  Used for layout and typography study only.

Date Calculation mode
- No genuine MIT reference is retained. The deterministic light/dark
  captures are the regression baseline.

Unit Converter mode
- microsoft-unit-converter-light.png: official microsoft/calculator GitHub
  VisualStates/Converter1.gif, frame 0 extracted to PNG (1026x894), Microsoft
  Corporation, MIT. No isolated Windows 11 Unit Converter screenshot was
  found in public MIT media, so this genuine Windows 10-era converter capture
  is the Unit reference and is used for layout study only.

Scientific mode
- microsoft-scientific-light.png: official microsoft/calculator GitHub
  VisualStates/Scientific1.gif, frame 0 extracted to PNG (853x886), Microsoft
  Corporation, MIT. Windows 10-era light layout with the History side pane
  open. Used for the aligned light-mode keypad-column comparison plus study.
- No genuine dark Scientific reference is retained; the deterministic dark
  capture is regression-gated.

Graphing mode
- No genuine MIT Graphing reference is retained; the dark Store screenshot
  was removed. The deterministic light/dark captures are regression-gated.
  No genuine light-mode Graphing reference was available either, so Graphing
  has no genuine-reference pixel gate.

They are reference-only evidence: never shipped in src/assets or packaged
artefacts. No Microsoft code, logos or screenshots were copied into the
implementation; the bundled Inter font is open-source under SIL OFL 1.1
(assets/fonts/OFL-Inter.txt).

Deterministic captures
----------------------
Standard mode captures:
captures/mscalc-light.png (sha256 846bd06105fd08615d1761e4408a3eb9ff56dcbde9362a11dc7f22346a8c00f1)
and captures/mscalc-dark.png (sha256 78ad59dc330050d4a2eaa43bf9f1ee0eaf98f5cd2ff69050e2cee611ce840b7c)
are deterministic 360x540 renders of this app through the CLI contract
`--theme light|dark --screenshot <file>`.

Every mode has deterministic light/dark captures under
docs/reference/captures/modes/ (each 360x540):

- mscalc-std-light.png, mscalc-std-dark.png
- mscalc-sci-light.png, mscalc-sci-dark.png
- mscalc-prog-light.png, mscalc-prog-dark.png
- mscalc-date-light.png, mscalc-date-dark.png
- mscalc-unit-light.png, mscalc-unit-dark.png
- mscalc-graph-light.png, mscalc-graph-dark.png

Capture command contract:

    ./target/debug/mscalc --mode std|sci|prog|date|unit|graph \
        --theme light|dark --screenshot <file.png>

Each mode capture's sha256 is recorded in
docs/reference/windows11-modes-evidence.json; `just test` verifies every
recorded capture hash against the files on disk so stale evidence fails tests.

Regenerate and verify with:

    just visual-reference   # refresh captures, JSON hashes/metrics and README hashes/metrics
    just visual             # capture to /tmp, run compares and the pixel regression gate

Evidence files:
- docs/reference/windows11-standard-evidence.json: Standard palette, geometry,
  deterministic capture hashes and comparison metrics.
- docs/reference/windows11-modes-evidence.json: retained MIT mode references,
  UI polish notes, deterministic capture hashes and light/dark compare metrics.

Comparison evidence
-------------------
Standard raw capture vs genuine reference (top-left shared area,
craft-anything web-pixels-compare --common-area --tolerance 8):

- light: 27867/161644 pixels differ (17.24%), layout_similarity 0.890,
  perceptual_similarity 0.658, common area 322x502.
- dark: 38660/171948 pixels differ (22.48%), layout_similarity 0.873,
  perceptual_similarity 0.513, common area 322x534.

Standard client-area aligned comparison (derived only in /tmp by cropping the
32 px titlebar from the genuine reference and bilinearly resizing to 360x540):

- light: 16845/194400 pixels differ (8.67%), layout_similarity 0.990,
  perceptual_similarity 0.855.
- dark: 17144/194400 pixels differ (8.82%), layout_similarity 0.982,
  perceptual_similarity 0.834.

The raw comparison is limited by the genuine screenshots including a 32 px
Windows titlebar and a different pixel size. The aligned comparison shows
the implemented layout, palette, typography scale and control geometry track
the reference closely. The official high-resolution GitHub screenshot has a
black desktop margin, different scale and color profile, so it is retained
for provenance rather than as the primary pixel gate.

Newer modes light/dark comparison (craft-anything web-pixels-compare,
360x540 matching captures, `just visual`):

- std:  194398/194400 pixels differ
- sci:  194393/194400 pixels differ
- prog: 194398/194400 pixels differ
- date: 194395/194400 pixels differ
- unit: 194394/194400 pixels differ
- graph: 194399/194400 pixels differ

All mode pairs are comparable, non-identical and pass the non-empty PNG and
light/dark palette checks. `just visual` also verifies dimensions and
non-empty PNG data for all twelve captures, then runs a per-mode pixel
regression gate: each fresh light/dark capture for all six modes (and the two
Standard captures under captures/mscalc-*.png) is compared with
craft-anything-cli web-pixels-compare --tolerance 0 against its committed
deterministic capture under docs/reference/captures/modes/ and must be
identical with 0 differing pixels. Any UI change therefore fails `just visual`
until `just visual-reference` refreshes the captures, deterministic JSON
hashes/metrics and README hashes/metrics.

Retained genuine Scientific light reference comparison (client-area aligned
crop generated under /tmp from the MIT VisualStates frame and resized to
360x540, common-area compare with tolerance; `just visual` enforces minimum
layout/perceptual similarity and maximum difference fraction, and
`just visual-reference` refreshes the metric in JSON and README):

- scientific-light: 146996/194400 pixels differ (75.62%), layout_similarity 0.263,
  perceptual_similarity 0.577.

Scientific light uses the MIT VisualStates GIF keypad-column crop with
tolerance 24 (old Windows 10 palette and open History pane). The dark
Scientific and Graphing reference comparisons were removed with the non-MIT
Store media and are unavailable; their deterministic captures remain covered
by the regression gate and light/dark palette compare.

HiDPI: the CLI screenshot contract has no --scale-factor flag; captures are
1x logical 360x540 under Xvfb and deterministic capture layout assertions in
tests/parity_golden.rs cover the Scientific/Graphing 360x540 geometry. HiDPI
scaling is documented as not pixel-gated.

The genuine Programmer and Unit references are study references only:
full-screen or older-layout images with window chrome and different scale,
used for layout/typography study. The committed deterministic captures, not
those genuine images, are the regression-gated baseline for Programmer, Date,
Unit and Graphing. Standard keeps its genuine-reference threshold comparison
and Scientific keeps its aligned light MIT-reference threshold comparison in
addition to the regression gate. Remaining differences across modes come from
the independent egui font, the six compact mode tabs in the top bar, and
independent vector approximations of icons.

`just test` also renders the default, light and dark Standard screenshots
under Xvfb and checks size, non-empty PNG data and pixel differences between
palettes.
