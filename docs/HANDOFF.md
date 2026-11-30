# บันทึกส่งต่องาน (Handoff)

ไฟล์นี้เป็นที่เดียวที่บอทและเอเจนต์อัปเดตสถานะโปรเจกต์เมื่อจบแต่ละเฟส
อ่านทั้งไฟล์ก่อนเริ่มงาน คู่กับ [`TEAM-RULES.md`](TEAM-RULES.md)

## Current status

- **Current phase:** Phase 0 (กฎทีมและบันทึกส่งต่องาน), in review
- **Open PRs:** [#59](https://github.com/namkangwaan/DocCraftTH/pull/59) — กฎทีมและบันทึกส่งต่องาน (open)
- **Decisions pending:**
  - Owner decides: merge of [#59](https://github.com/namkangwaan/DocCraftTH/pull/59)
  - Chief of Staff (PM) and the owner decide: accept the new craft-libs rev `0a6e42b8` → `6afe03f5`, plus craft-nightly at `8945bdb0` (ต้อง rebuild ครั้งใหญ่ ไม่ทำในเฟสนี้)
  - Chief of Staff (PM) and the owner decide: sync จาก upstream ก่อนหรืองานแถบเมนูและฟอนต์เสร็จก่อน
- **Next work:**
  - Phase 1 menu bar alignment, in progress; then safe-by-default mode, pending DTH-Guard's in-app verification
  - After those two decisions: real upstream sync on branch `sync/upstream-YYYY-MM` (ยังไม่สร้างสาขา และยังไม่ push)
  - DTH-Guard first audit (`docs/security/AUDIT-2026-12.md` on branch `cursor/pdf-untrusted-audit-b106`): no Critical, 1 High (QR-001, unverified in app), Medium items awaiting in-app verification; planned fix A = bump `url` to 2.5.9 and `curve25519-dalek` to 5.1.0 (match upstream)

## วิธีอัปเดต (How to update)

- เมื่อจบแต่ละขั้น (phase, fix, sync, หรือ report) เอเจนต์ทุกตัวต้องอัปเดตหัวข้อ «Current status» ด้านบนก่อนอย่างอื่น ให้ทั้งสี่ช่องตรงกับความจริงล่าสุด: current phase, open PRs (พร้อมลิงก์), decisions pending (ระบุว่าใครเป็นคนตัดสิน), และ next work
- รายงานที่ไม่มี PR (เช่น DTH-Guard หรือ DTH-Sync) ส่งสรุปให้ DTH-Dev หรือคนที่เปิด PR ถัดไป คนนั้นบันทึกลง Current status และเพิ่มรายการใหม่ไว้บนสุดของ «Reports» อย่าเขียนทับรายงานเก่า
- อ่านไฟล์นี้ก่อนเริ่มเฟส แล้วทำงานตามเฟสที่ถึงคิวใน «แผนที่ยังไม่เริ่ม»
- เมื่อเฟสจบ ให้เพิ่มรายการใหม่ไว้บนสุดของ «สถานะ» อย่าเขียนทับหรือลบรายการเก่า
- รายการที่จบควรบอกสี่อย่าง: ทำอะไรเสร็จ, ลิงก์ PR, สิ่งที่เจ้าของต้องตรวจบน UI, เฟสถัดไป
- ย้ายเฟสที่เริ่มแล้วออกจาก «แผนที่ยังไม่เริ่ม» มาไว้ใน «สถานะ» แผนที่ยังไม่ถึงคิวให้คงไว้
- งานที่ไม่มีหน้าจอให้กดทดสอบ ให้เขียนว่าไม่ได้เปิดเว็บแอป และตรวจอะไรแทน
- สถานะเฟสเขียนที่ไฟล์นี้เท่านั้น CHANGELOG บันทึกว่าอะไรเปลี่ยน README และเอกสารวิจัยไม่ใช่บันทึกส่งต่องาน

## Reports

รายงานที่ไม่มี PR รายการใหม่อยู่บนสุด ไม่มีการ push จากรายงานเหล่านี้

### DTH-Sync — upstream sync report (2026-12-01)

รายงานอย่างเดียว ไม่มีอะไรถูก push และไม่มี PR

- `main` ของฟอร์กตามหลัง `storytold/pdfcraft` `main` `9a9534b27` (v0.23.1+) อยู่ 92 commits แบบ first-parent
- merge base: `4f23ee1c1`
- ทดลอง merge แล้วชน 142 ไฟล์ จุดเสี่ยงคือไฟล์ฟอนต์ไทยที่ใช้ร่วมกัน, forms, OCR, command table, QR, ไฟล์ที่ถอดแบรนด์แล้ว, และ `crates/ui-egui/src/chrome/mode_bar.rs`
- รอ Chief of Staff (PM) และเจ้าของตัดสิน: รับ craft-libs rev `0a6e42b8` → `6afe03f5` พร้อม craft-nightly ที่ `8945bdb0` หรือไม่ (ต้อง rebuild ครั้งใหญ่) และจะ sync ก่อนหรืองานแถบเมนูกับฟอนต์เสร็จก่อน
- ขั้นถัดไปหลังได้คำตัดสิน: sync จริงบนสาขา `sync/upstream-YYYY-MM`

### DTH-Guard — first audit

รายงานอย่างเดียว บันทึกในสาขา `cursor/pdf-untrusted-audit-b106` ไฟล์ `docs/security/AUDIT-2026-12.md` (ไฟล์นั้นไม่อยู่ใน PR นี้)

- ไม่มี Critical
- High 1 รายการ: QR-001 ยังไม่ตรวจในแอป
- รายการ Medium รอการตรวจในแอป
- แผนแก้ A: ขยับ `url` เป็น 2.5.9 และ `curve25519-dalek` เป็น 5.1.0 ให้ตรงกับ upstream ยังไม่ทำใน PR นี้

## สถานะ (Status)

รายการใหม่อยู่บนสุด

### เฟส 1 — จัดแนวแถบเมนู (Menu bar alignment)

สถานะ: กำลังทำ (in progress)

- ดูช่อง Next work งานนี้ยังไม่มี PR ในบันทึกนี้
- หลังจากเฟส 1: safe-by-default mode รอการตรวจในแอปจาก DTH-Guard

### เฟส 0 — กฎทีมและบันทึกส่งต่องาน (2026-11-30)

สถานะ: เปิด pull request แล้ว ยังไม่ merge

- PR: https://github.com/namkangwaan/DocCraftTH/pull/59
- สาขา: `cursor/team-rules-phase-0-e7b1` (ไม่ push เข้า `main`)
- เพิ่มกฎทีมที่ `docs/TEAM-RULES.md`, บันทึกนี้, `CHANGELOG.md`, และย่อหน้าชี้ทางท้าย `AGENTS.md` กับ `CLAUDE.md`
- ไม่มีโค้ด จึงไม่ได้ build และไม่ได้เปิดเว็บแอป `apps/pdfcraft-web`
- เจ้าของยังไม่ต้องตรวจหน้า UI ของเฟสนี้
- เฟสถัดไป: เฟส 1 จัดแนวแถบเมนู เริ่มเมื่อเจ้าของสั่ง และหลังเฟส 0 รวมเข้า `main` แล้วเท่านั้น

## แผนที่ยังไม่เริ่ม (Planned)

### เฟส 2 — ตัวเลือกฟอนต์ไทย (Thai font picker)

รวมรายการที่ซ้ำและจัดกลุ่ม (dedupe / grouping) และเพิ่มฟอนต์ OFL ใหม่
ยังไม่เริ่ม

### เฟส 3 — ชุดฟอนต์ในโค้ดและ CI (`thai_fonts.rs`)

ทำความสะอาด `thai_fonts.rs` และชุดฟอนต์ที่ CI ใช้
ยังไม่เริ่ม
