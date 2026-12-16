# KB: lessons from Thai edit, editable OCR and QR scan faults (2026-12-07)

For agents: read before touching `crates/fonts` (Thai planning), `crates/engine/src/ocr.rs`,
`crates/engine/src/qr.rs` or the edit-text fallback in `crates/edit/src/text/`. Each entry is a
fault that was found on a real file, its root cause, and what to do next time.

## 1. Editable OCR output showed "?" for Thai vowel and tone marks

- **Symptom.** `ocr_recognize output_mode=editable` on a Thai scan drew "?" for ะ ั า ิ ี ึ ื ุ ู
  and ่ ้ ๊ ๋ ์ (any character whose glyph has zero advance). Searchable output was fine because
  its text is invisible and carries a ToUnicode map.
- **Root cause.** `glyph_in_face` in `crates/fonts/src/script.rs` treated a zero advance width as
  "no glyph", so `TextPlan::for_words` could not plan the mark and counted it in `missing()`.
  Thai combining marks legitimately have zero advance.
- **Fix.** Accept a zero advance for Thai marks (`is_thai_mark`). Tests:
  `thai_vowel_and_tone_marks_get_their_own_codes_instead_of_a_question_mark` (fonts) and
  `editable_output_keeps_thai_vowel_and_tone_marks` (engine).
- **Rule.** Never use "advance == 0" as a missing-glyph signal for a script with combining
  marks. Test a string with marks, not only base letters.
- **Known limit.** Glyphs are drawn one character at a time without shaping, so a tone mark
  stacked on a vowel (นี้) may sit slightly off. Look at a render before claiming it is right.

## 2. "Edit text failed: the BIZ UDPGothic fallback font has no glyph for ส"

- **Symptom.** Editing a Thai line (even after choosing Athiti or Google Sans) refused with a
  message naming the Japanese fallback font.
- **Cause.** The styled path falls back to Type 3 faces (`type3_faces` = Japanese, Latin, Hebrew,
  never Thai) when the source font cannot encode the text. The old message named the wrong font
  and gave no way out.
- **Fix (message only).** `no_glyph_for` and `no_fallback_font` in
  `crates/edit/src/text/fallback.rs` now say the text's font cannot draw Thai and point to the
  font menu, Load font and Installed fonts. Test:
  `thai_text_a_font_cannot_draw_is_refused_by_naming_the_font_choice_not_the_japanese_fallback`.
- **Open.** Why choosing an installed Thai font in the GUI did not avoid the fallback is not
  explained. Reproduce in the GUI before changing the path. By design the source face is kept
  until the user picks another Thai face explicitly.

## 3. QR scanner found nothing on a styled (dotted) QR

- **Symptom.** `page_qr_codes` returned 0 on page 2 of a scanned Thai circular whose QR draws
  each module as a small round dot. The decoder (rqrr) located the code but failed with
  `DataEcc` or `FormatEcc`.
- **Cause.** Round dots sampled at the module centre fall on faint or light pixels after the
  usual 3 x 3 blur and Otsu split.
- **Fix.** A third pass, `scan_qr_merged_dots`: blur three times, then split at a high level
  (Otsu raised toward white, capped at `MERGED_DOTS_MAX_LEVEL` = 200). Regression test:
  `dotted_code_is_found_by_the_merged_dots_pass`.
- **Result.** With the fix `page_qr_codes` on `w18-2567.pdf` page 2 returns
  `http://circular.otepc.go.th/files/w18-2567-FileAttachment.pdf`. Nine random PDFs from the
  circular folder (first, second and last page of each) gave the same codes before and after, so
  nothing regressed there.
- **Rules learned the hard way.**
  - Test with this app's own render, not another tool's. A fix that worked on a PyMuPDF render
    (min filter 3 x 3) failed on the app's sharper render.
  - Test on the whole page, not a crop. The Otsu level of a mostly white page is near 200, so a
    rule derived from Otsu alone turned text fringes black and found no grid.
  - Take the threshold range from a sweep (blur 1..4 x level 150..210) and pick the middle of
    the region where both renders decode.
  - A synthetic dotted test needs dots of about 0.36 of the module pitch; 0.3 was too faint.

## 4. Straighten and turn the page before any scan (QR or OCR)

A tilted or sideways page lowers every decoder's hit rate, so the page must be as upright as it
can be made before QR scanning or OCR runs.

- **Order.** Detect orientation (portrait or landscape, 0/90/180/270 turns), then deskew, then
  scan or recognise. Do this every time, not only when a first attempt fails.
- **What exists.** OCR does it (`docs/ocr-auto-deskew.md`, PR #40: orientation turns and a small
  deskew angle, e.g. 0.46 degrees on the sample). The QR scan path (`scan_page` in
  `crates/engine/src/qr.rs`) reuses the same straightener (`pdfcraft_ocr::deskew`) as a last
  pass: only when the plain passes found no code, the 150 DPI render (and the 300 DPI render when
  that pass applies) is straightened and the passes run again. Found boxes are mapped back
  through the straightener's inverse transform, so `rect_user` stays in the page as rendered.
- **Why a last pass and not a first step.** A page the plain passes already read is left exactly as
  it was, so no earlier result can change. The measurement (`analyze`, tens of milliseconds per
  A4 page) is paid only on pages that would otherwise show no code. QR decoding itself does not
  care about quarter turns, but the skew measurement does, so orientation detection is on.
- **Test.** `a_code_found_on_a_turned_copy_maps_back_to_the_render` guards the mapping. Check a
  real tilted scan by hand: rotate a page image a few degrees, embed it in a PDF, and run the QR
  tool before and after.
- **Rule.** Any new image-reading feature (barcode, form, table, OCR) must straighten first, and
  say in its docs how it does so.

### Orientation: do not trust a confident reading

- A page read on its side gives a few characters at a high confidence (119 characters at 96.7 on a
  page turned 90 degrees; 1725 at 96.0 upright). Gating the orientation check on low confidence
  and accepting the first good-looking turn both failed on real pages.
- Rank orientations by confident characters (`reading_score` in `crates/engine/src/ocr.rs`), also
  check pages deskew judges to lie on their side, and compare all turns. See
  `docs/ocr-auto-deskew.md` (2026-12-07).
- Any new check that picks between orientations or readings must compare how much was read, not
  only how sure the engine was.

## 5. Process faults that cost hours

- A debug build of the CLI plus tests took 35 minutes cold. Fix every known problem, then run one
  gate script (fmt, clippy, tests, build) instead of re-running after each edit.
- Changing a function signature breaks tests in sibling files (`qr/encode_tests.rs`). Grep for the
  name before building.
- clippy `type_complexity` rejects an array of `fn` pointers; call the passes directly.
- `cargo fmt --check` already fails on `crates/fonts/src/lib.rs` (not ours). Do not widen scope to
  fix it inside an unrelated change.
- The CLI needs `PDFCRAFT_MODELS` (the installed app's `models` folder) for OCR when built outside
  the installer layout.
- Build output goes in `C:\dthbuild` (D: is too small). Delete finished target folders.

## Editable OCR layout and font (branch `fix/ocr-editable-layout`)

- **Symptom.** Editable OCR output looked like Word text in the wrong font: every word its own size, no spaces between words, each word on a slightly different baseline, and Edit text refused the text as "turned" (the scan's tilt was copied into every `Tm`).
- **Cause.** Each word was sized from its own box height (a tone mark makes a box taller), placed with a rotated `Tm`, and a gap was never written. The Thai readers also draw a box up to the start of the next word, so touching boxes carried no gap at all.
- **Fix.** `crates/ocr/src/layout.rs` sets one size per script per line (what makes the words as wide as their boxes), one flat baseline, upright text up to 5 degrees of tilt, and a real space between separate words (a touching pair is drawn shorter by 0.2 em). The default Thai face of the editable output is now THSarabun (`pdfcraft_fonts::document_thai_output_font`), not Noto Sans Thai, because Noto reads as a UI font in a document.
- **Rule.** Size from widths in the drawing face, never from box heights; keep the scan's tilt out of editable text; a separate word is always a separate word in the text.
- **List markers.** "๑." read as "๑," at the start of a Thai line is corrected (`is_list_marker_with_comma`).
