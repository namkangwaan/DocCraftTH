# บันทึกส่งต่องาน (Handoff)

ไฟล์นี้เป็นที่เดียวที่บอทและเอเจนต์อัปเดตสถานะโปรเจกต์เมื่อจบแต่ละเฟส
อ่านทั้งไฟล์ก่อนเริ่มงาน คู่กับ [`TEAM-RULES.md`](TEAM-RULES.md)

## Current status

ณ 2026-12-01 (Asia/Bangkok)

- **Current phase:** Phase 0 (กฎทีม), in review. Chief of Staff ส่งต่อว่าเจ้าของอนุมัติให้ merge [#59](https://github.com/namkangwaan/DocCraftTH/pull/59) แล้ว DTH-Dev ยังไม่ merge จนกว่า CI (Web App WASM, Windows App) จะผ่าน และเจ้าของยืนยันตรงอีกครั้ง
- **Open PRs:** [#59](https://github.com/namkangwaan/DocCraftTH/pull/59) — กฎทีมและบันทึกสถานะ (open, ยังไม่ merge)
- **Decisions pending:**
  - เจ้าของยืนยันตรง ผ่าน Chief of Staff: merge #59 หลัง CI ผ่าน
  - เจ้าของตัดสินผ่าน Chief of Staff: craft-libs rev `6afe03f5b` ยังไม่ได้รับอนุมัติ รวมการเปลี่ยน toolchain ในสาขา sync ของ Claude
  - เจ้าของตัดสินผ่าน Chief of Staff: รับสาขา sync ของ Claude เมื่อถูก push หรือไม่
  - เจ้าของอนุมัติการลงมือ safe-by-default หลังผลตรวจในแอปของ DTH-Guard
- **Next work:** ทำทีละเรื่อง ถาม PM ก่อนเปิด cloud agent ใหม่
  1. merge #59 หลัง CI ผ่านและเจ้าของยืนยันตรง
  2. DTH-Guard fix A พร้อมตรวจในแอป
  3. เฟส 1 เฉพาะหลักฐาน โค้ดรอสาขา upstream-merge ในเครื่องเจ้าของ ระหว่างนี้ห้ามแตะ `fonts.rs` หรือไฟล์ฟอนต์
  4. DTH-Sync รอ เมื่องานถึงคิวให้ตรวจสาขาของ Claude รายงานในห้องทีม และบอก Chief of Staff ก่อนเปิด cloud agent
  - เฟส 2 ถูกบล็อกจนกว่าผลทดสอบฟอนต์ UI จะมา เฟส 3 ทำทีหลัง
  - ถ้า sync แล้ว `Cargo.lock` ชนที่ DEP-008 หรือ DEP-009 ให้ใช้เวอร์ชันเดียวกับ fix A
  - ถ้าสาขา Claude ต้องแก้ DTH-Sync เปิด `sync/upstream-2026-12` จากสาขานั้น และไม่แก้สาขา Claude

## รายการงาน

ทุก PR อัปเดตรายการนี้ เพื่อให้ทีมตอบคำถามสถานะจากรายการนี้ได้

### เสร็จแล้ว

- กฎทีม, HANDOFF, CHANGELOG — DTH-Dev — [#59](https://github.com/namkangwaan/DocCraftTH/pull/59) อนุมัติแล้ว merge หลัง CI
- รายงาน audit รอบแรก — DTH-Guard — `docs/security/AUDIT-2026-12.md` สาขา `cursor/pdf-untrusted-audit-b106`
- รายงานตรวจ sync อย่างเดียว — DTH-Sync — ไม่มี PR
- เริ่มตรวจเฟส 1 กับ upstream `9a9534b27` — DTH-Dev
- ตรวจในแอปจริงของ DTH-Guard เสร็จแล้ว — DTH-Guard — `docs/security/AUDIT-2026-12.md` สาขา `cursor/pdf-untrusted-audit-b106` คอมมิต `67a047fb9` ไม่มี PR เทส `audit_runtime` ผ่าน 7/7
- การตัดสินใจ 2026-12-01: ถ้าสาขา Claude ต้องแก้ DTH-Sync เปิด `sync/upstream-2026-12` จากสาขานั้น และไม่แก้สาขา Claude เพราะเจ้าของยังทำในเครื่อง — PM
- การตัดสินใจ 2026-12-01: ลำดับแก้ B (QR-001) กับ Medium ที่ยืนยันแล้ว PM จัดเมื่อมีผลในแอป ข้อที่ยืนยันไม่ได้ไม่แก้ — PM

### กำลังทำ

- fix A (`url` 2.5.9, `curve25519-dalek` 5.1.0, `form_urlencoded` 1.2.3) — DTH-Guard — PR กำลังเปิด
- เฟส 1 เฉพาะหลักฐาน — DTH-Dev
- บันทึกสถานะนี้ — DTH-Dev — [#59](https://github.com/namkangwaan/DocCraftTH/pull/59)

### รอเจ้าของโปรเจกต์ตัดสิน

- craft-libs rev `6afe03f5b` (rebuild ครั้งใหญ่) — เจ้าของ
- merge ของ sync PR ในอนาคต — เจ้าของ
- ไฟล์ไทยที่ชนในสาขา Claude ทีละไฟล์ — เจ้าของ
- merge PR ของ fix A หลังทดสอบ preview — เจ้าของ
- อนุมัติโหมด safe-by-default — เจ้าของ
- ทุกการ merge รวม #59 หลัง CI — เจ้าของ
- release, full rebuild, installer เฉพาะเมื่อเจ้าร้องขอ และหลังทดสอบเว็บแอป — เจ้าของ

### รอ PM ตัดสิน

- ลำดับงานหลัง fix A — PM
- อนุมัติ cloud agent ใหม่ — PM
- หยุดงานเมื่อโคว่ารายวันใกล้เต็ม — PM
- รับลำดับแก้ที่ DTH-Guard เสนอหรือไม่: (1) JS-002 พร้อมโหมดปลอดภัย ระดับฟีเจอร์ โดย DTH-Dev (2) PATH-003 (3) UI-004 (4) EMB-005 — PM
- ตัดแก้ B (QR-001) ออกจากคิวตามที่ DTH-Guard เสนอหรือไม่ — PM

### ยังไม่ดำเนินการ (ทำเมื่อร้องขอ)

- แก้โค้ดเฟส 1 บนโครงสร้าง upstream ใหม่ — DTH-Dev — หลังสาขา Claude
- ตัดฟอนต์ซ้ำในตัวเลือกฟอนต์เอกสาร (คง Sarabun กับ Noto Sans Thai, ตัด Prompt กับ Mitr) รอผลทดสอบฟอนต์ UI — ยังไม่มอบหมาย
- เลือกฟอนต์ UI รอผลทดสอบเดียวกัน — ยังไม่มอบหมาย
- upstream sync รอสาขา Claude และคำตัดสิน craft-libs — DTH-Sync
- ตรวจสาขา Claude แล้วเปิด sync PR พร้อม CHANGELOG, README, HANDOFF และลิงก์พรีวิวเว็บแอป — DTH-Sync — `sync/upstream-2026-12`
- ลงมือโหมด safe-by-default — DTH-Dev — หลังผล DTH-Guard และอนุมัติ
- แก้ B (QR-001) — DTH-Guard — ทำซ้ำไม่ได้ ถูกปรับเป็น Low DTH-Guard เสนอให้ตัดออกจากคิว รอ PM
- Medium JS-002, PATH-003, UI-004, EMB-005 — ยังไม่มอบหมาย
- Low CRYPT-006 (RC4), DOS-007 (decode budget 256 MiB) — ยังไม่มอบหมาย
- ตรวจความปลอดภัยสาขา Claude โดยเฉพาะ `xfa.rs` — DTH-Guard
- parser fuzzing — ยังไม่มอบหมาย
- ทดสอบการจัดวางฟอนต์ใหม่หลัง sync — ยังไม่มอบหมาย
- เฟส 3 ทำความสะอาด `thai_fonts.rs` และชุดฟอนต์ใน CI — ยังไม่มอบหมาย

## วิธีอัปเดต (How to update)

- เมื่อจบแต่ละขั้น (phase, fix, sync, หรือ report) เอเจนต์ทุกตัวต้องอัปเดตหัวข้อ «Current status» และ «รายการงาน» ก่อนอย่างอื่น ให้ current phase, open PRs (พร้อมลิงก์), decisions pending (ใครเป็นคนตัดสิน), และ next work ตรงกับความจริงล่าสุด
- รายงานที่ไม่มี PR (เช่น DTH-Guard หรือ DTH-Sync) ส่งสรุปให้ DTH-Dev หรือคนที่เปิด PR ถัดไป คนนั้นบันทึกลง Current status และเพิ่มรายการใหม่ไว้บนสุดของ «Reports» อย่าเขียนทับรายงานเก่า
- อ่านไฟล์นี้ก่อนเริ่มเฟส แล้วทำงานตามเฟสที่ถึงคิวใน «แผนที่ยังไม่เริ่ม»
- เมื่อเฟสจบ ให้เพิ่มรายการใหม่ไว้บนสุดของ «สถานะ» อย่าเขียนทับหรือลบรายการเก่า
- รายการที่จบควรบอกสี่อย่าง: ทำอะไรเสร็จ, ลิงก์ PR, สิ่งที่เจ้าของต้องตรวจบน UI, เฟสถัดไป
- ย้ายเฟสที่เริ่มแล้วออกจาก «แผนที่ยังไม่เริ่ม» มาไว้ใน «สถานะ» แผนที่ยังไม่ถึงคิวให้คงไว้
- งานที่ไม่มีหน้าจอให้กดทดสอบ ให้เขียนว่าไม่ได้เปิดเว็บแอป และตรวจอะไรแทน
- สถานะเฟสเขียนที่ไฟล์นี้เท่านั้น CHANGELOG บันทึกว่าอะไรเปลี่ยน README และเอกสารวิจัยไม่ใช่บันทึกส่งต่องาน

## Reports

รายงานที่ไม่มี PR รายการใหม่อยู่บนสุด ไม่มีการ push จากรายงานเหล่านี้

### Security (DTH-Guard) — 2026-12-01

รายงานอย่างเดียว ไม่มี PR อยู่ที่ `docs/security/AUDIT-2026-12.md` สาขา `cursor/pdf-untrusted-audit-b106` คอมมิต `67a047fb9` เทส `cargo test -p pdfcraft-ui-egui --lib audit_runtime` ผ่าน 7/7

- Medium ที่ยืนยันแล้ว: JS-002 (สคริปต์หน้า `/AA` `/O` ส่ง `LaunchUrl` เป็นลิงก์ที่ค้างไว้), PATH-003 (ลิงก์เส้นทางสัมพัทธ์เปิดไฟล์โดยไม่ถาม และตาม symlink), UI-004 (ไฟล์ repro ซ่อนเมนูและแถบเครื่องมือทั้งหมดโดยไม่ถาม), EMB-005 (portfolio เปิด PDF ที่ฝังเป็นแท็บใหม่เอง)
- Low ที่ยืนยันแล้ว: CRYPT-006 (ยังรับ RC4 40/128-bit), DOS-007 (decode budget 256 MiB)
- ทำซ้ำไม่ได้: QR-001 ไฟล์สแกนเนอร์ไม่ได้ถูกคอมไพล์เข้ามา (ไม่มี `mod`) จึงปรับเป็น Low DTH-Guard เสนอให้ตัดแก้ B ออกจากคิว ถ้าจะเปิดสแกนเนอร์ในอนาคตต้องผ่าน `document_url` พร้อมการยืนยัน
- โหมดปลอดภัย: สคริปต์ฟอร์มยังทำงาน (`/CO` ลำดับคำนวณ, รูปแบบตัวเลข, ตรวจวันที่) ปิด JavaScript ทั้งหมดทำให้คำนวณพัง จึงใช้ทางนั้นไม่ได้ บล็อกคำขอที่ออกนอกเอกสาร (`LaunchUrl`, Submit, เปิดไฟล์, พิมพ์) ที่ `Host::request` (`crates/js/src/host.rs:75`) UI-004, PATH-003, EMB-005 เลี่ยงจุดนี้ได้ ต้องมีตัวกันแยกที่ `open_bytes`, `open_remote_link`, `present_portfolios`
- แก้ A ยังทำอยู่: `url` 2.5.9 + `curve25519-dalek` 5.1.0 (+ `form_urlencoded` 1.2.3) PM อนุมัติแล้ว PR กำลังเปิด การ merge โหมดปลอดภัยยังรอเจ้าของ
- เสนอให้ PM ตัดสินลำดับแก้: (1) JS-002 พร้อมโหมดปลอดภัย ระดับฟีเจอร์ โดย DTH-Dev (2) PATH-003 (3) UI-004 (4) EMB-005 และตัดแก้ B

### บันทึกสถานะทีม (2026-12-01, Asia/Bangkok)

บันทึกลง PR #59 ไม่ได้ merge และไม่ได้ push เข้า `main`

- **#59:** Chief of Staff ส่งต่อว่าเจ้าของอนุมัติให้ merge DTH-Dev รอ CI (Web App WASM, Windows App) ผ่าน และรอเจ้าของยืนยันตรง ก่อนลงมือ merge
- **Upstream sync:** เจ้าของยืนยันว่าเซสชัน Claude ในเครื่องชื่อ "Superpowers upstream sync (fork)" กำลัง merge PdfCraft จาก upstream เข้าฟอร์ก DTH-Sync หยุด sync ของตัวเอง งานถัดไปคือตรวจสาขาของ Claude เมื่อถูก push รายงานในห้องทีม และบอก Chief of Staff ก่อนเปิด cloud agent ห้ามนำแบรนด์ ArtCraft หรือ PdfCraft กลับมา และห้ามเขียนทับงานภาษาไทย craft-libs rev `6afe03f5b` ยังไม่ได้รับอนุมัติ การเปลี่ยน toolchain ก็ยังไม่ได้รับอนุมัติ จนกว่าเจ้าของจะตัดสินผ่าน Chief of Staff ถ้า `Cargo.lock` ชนที่ DEP-008 หรือ DEP-009 ให้ใช้เวอร์ชันเดียวกับ fix A
- **งานฟอนต์ของ Claude:** ใช้ผลแค่เลือกฟอนต์ UI การแก้โค้ดต้องผ่าน PR ของทีม หลัง sync ต้องทดสอบการจัดวางฟอนต์ใหม่ ฟอนต์เอกสารเริ่มต้นยังเป็น TH Sarabun (`THSarabun`) Claude ยังไม่เห็นกฎทีมจนกว่า #59 จะ merge
- **เฟส 1** (menu bar กับ tab ไม่ตรงกัน, ขนาดตัวอักษรของ tab): ตอนนี้ทำเฉพาะหลักฐาน คือ repro, screenshot, สาเหตุ, และไฟล์กับบรรทัดในโครงสร้าง `mode_bar.rs` ใหม่ของ upstream `9a9534b27` ที่ต้องแก้ แก้โค้ดเมื่อสาขา upstream ของ Claude เข้ามาแล้ว และแก้ครั้งเดียวบนโครงสร้างใหม่
- **DTH-Guard:** รายละเอียดอยู่ในหัวข้อ «Security (DTH-Guard) — 2026-12-01» ด้านล่าง
- **Safe-by-default:** ข้อเสนอของ DTH-Dev ที่ PM รับแล้ว บล็อกเฉพาะสิ่งที่ทำงานเองหรือออกนอกเอกสาร (สคริปต์ตอนเปิดเอกสารหรือเปิดหน้า `/AA` `/O`, Launch, GoToR, การเปิดไฟล์ฝังอัตโนมัติ, การซ่อนเมนูที่ PDF สั่ง, การเปิด URL หรือเมล) สคริปต์จัดรูปแบบและคำนวณของฟอร์มยังทำงานได้ การลงมือรอผลตรวจในแอปของ DTH-Guard และอนุมัติจากเจ้าของ
- **กระบวนการทีม:** อยู่ใน [`TEAM-RULES.md`](TEAM-RULES.md) Chief of Staff คือ PM และตัดสินลำดับงาน dr eggbot v2 ดูแลบทบาทกับบริบท ห้องทีมเป็นของทีมเท่านั้น คำถามถึงเจ้าของผ่าน PM แบบส่วนตัว ใช้ไม่เกิน 25% ของโคว่ารายสัปดาห์ต่อวัน ทำทีละเรื่อง และถาม PM ก่อนเปิด cloud agent ใหม่ ลำดับคือ merge #59 → fix A พร้อมตรวจในแอป → เฟส 1 เฉพาะหลักฐาน → DTH-Sync รอ
- **งานถัดไป:** เจ้าของยังต้องตัดสิน craft-libs rev bump และสาขา sync ของ Claude เฟส 2 รอผลทดสอบฟอนต์ เฟส 3 ทำทีหลัง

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

สถานะ: evidence-only (2026-12-01) ยังไม่แก้โค้ด

- เก็บ repro, screenshot, สาเหตุ, และจุดใน `mode_bar.rs` ของ upstream `9a9534b27`
- ระหว่างเฟส 1 ห้ามแตะ `fonts.rs` หรือไฟล์ฟอนต์
- แก้โค้ดครั้งเดียวหลังสาขา sync ของ Claude เข้ามาแล้ว
- safe-by-default ยังไม่ลงมือ รอผลตรวจในแอปของ DTH-Guard และอนุมัติจากเจ้าของ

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
ยังไม่เริ่ม ห้ามเปลี่ยนฟอนต์จนกว่าผลทดสอบฟอนต์ UI จะมา ฟอนต์เอกสารยังเป็น TH Sarabun รายการทำความสะอาดฟอนต์ซ้ำที่ตกลงกันใช้กับตัวเลือกฟอนต์เอกสาร

### เฟส 3 — ชุดฟอนต์ในโค้ดและ CI (`thai_fonts.rs`)

ทำความสะอาด `thai_fonts.rs` และชุดฟอนต์ที่ CI ใช้
ยังไม่เริ่ม
