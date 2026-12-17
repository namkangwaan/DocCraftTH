# บันทึกส่งต่องาน (Handoff)

ไฟล์นี้เป็นที่เดียวที่บอทและเอเจนต์อัปเดตสถานะโปรเจกต์เมื่อจบแต่ละเฟส
อ่านทั้งไฟล์ก่อนเริ่มงาน คู่กับ [`TEAM-RULES.md`](TEAM-RULES.md)

## Current status

ณ 2026-12-17 (Asia/Bangkok)

- **Current phase:** Safe mode (JS-002, PATH-003, UI-004, EMB-005) เสร็จแล้ว merge เข้า `main` ที่ #64 (`d440eb1c7`, 2026-12-17 ตามที่เจ้าของอนุมัติ) JS-002 กรองที่ `JsOutput::absorb` (#65) และที่ `Host::request`, UI-004/EMB-005 ใช้ของ `main` ยังไม่มี DTH-Guard ตรวจรอบหลัง merge งานถัดไปคือเฟส 1
- **Open PRs:**
  - [#59](https://github.com/namkangwaan/DocCraftTH/pull/59) — กฎทีมและบันทึกสถานะ (open, ยังไม่ merge)
  - [#60](https://github.com/namkangwaan/DocCraftTH/pull/60) — fix A — DTH-Guard — สาขา `cursor/rustsec-url-dalek-496c` ยังไม่ merge
- **Decisions pending:**
  - การ merge ทุก PR ต้องได้รับการอนุมัติจากเจ้าของ หลัง DTH-Guard ตรวจความปลอดภัย ไม่ merge เอง
  - DTH-Guard ตรวจ #64 หลัง merge (รอบ 1 ตรวจโค้ดก่อน merge `main`)
  - เจ้าของยืนยันตรง ผ่าน Chief of Staff: merge #59 หลัง CI ผ่าน
  - เจ้าของตัดสินผ่าน Chief of Staff: craft-libs rev `6afe03f5b` ยังไม่ได้รับอนุมัติ รวมการเปลี่ยน toolchain ในสาขา sync ของ Claude และส่วนต่างขนาดตัวอักษรแท็บ 0.5pt ที่เป็นข้อจำกัดของ craft-libs ยังไม่ทำ
  - เจ้าของตัดสินผ่าน Chief of Staff: รับสาขา sync ของ Claude เมื่อถูก push หรือไม่
- **Next work:**
  1. เฟส 1 จัดแนวแถบเมนูบน — พักไว้ รอเจ้าของตัดสินเรื่อง craft-libs ดู «เฟส 1» ด้านล่าง (ย้าย `menu_bar_ui` เข้า `Bar` ไม่ได้ผล)
  2. CRYPT-006 (RC4) กับ DOS-007 (decode budget 256 MiB) ทำทีหลัง
  3. เทสที่แกว่ง `script_dialog::review13_ui_tests::non_active_comparison_document_completes_native_script` (`crates/ui-egui/src/script_dialog.rs` แถว 585) ล้มครั้งหนึ่งบน Windows CI ของ PR เอกสาร #59 แต่ผ่านบน `main` และ PR #60 งานนี้ไม่ได้แก้ ถ้ามีการแตะ JS worker ให้รันเทสนี้ในเครื่อง บันทึกเป็นงานค้างแยก
  - DTH-Sync รอ เมื่องานถึงคิวให้ตรวจสาขาของ Claude รายงานในห้องทีม และบอก Chief of Staff ก่อนเปิด cloud agent
  - เฟส 2 ถูกบล็อกจนกว่าผลทดสอบฟอนต์ UI จะมา เฟส 3 ทำทีหลัง
  - ถ้า sync แล้ว `Cargo.lock` ชนที่ DEP-008 หรือ DEP-009 ให้ใช้เวอร์ชันเดียวกับ fix A
  - ถ้าสาขา Claude ต้องแก้ DTH-Sync เปิด `sync/upstream-2026-12` จากสาขานั้น และไม่แก้สาขา Claude
  - DTH-Guard ทำ fix A ให้จบก่อน และตัด PATH-003 ออกจากคิวของตัวเอง
  - DTH-Sync รอ เมื่องานถึงคิวให้ตรวจสาขาของ Claude รายงานในห้องทีม และบอก Chief of Staff ก่อนเปิด cloud agent
  - เฟส 2 ถูกบล็อกจนกว่าผลทดสอบฟอนต์ UI จะมา เฟส 3 ทำทีหลัง
  - ถ้า sync แล้ว `Cargo.lock` ชนที่ DEP-008 หรือ DEP-009 ให้ใช้เวอร์ชันเดียวกับ fix A
  - ถ้าสาขา Claude ต้องแก้ DTH-Sync เปิด `sync/upstream-2026-12` จากสาขานั้น และไม่แก้สาขา Claude

## รายการงาน

ทุก PR อัปเดตรายการนี้ เพื่อให้ทีมตอบคำถามสถานะจากรายการนี้ได้

### เสร็จแล้ว

- กฎทีม, HANDOFF, CHANGELOG — DTH-Dev — [#59](https://github.com/namkangwaan/DocCraftTH/pull/59) อนุมัติแล้ว merge หลัง CI
- รายงาน audit รอบแรก — DTH-Guard — `docs/security/AUDIT-2026-12.md` สาขา `cursor/pdf-untrusted-audit-b106`
- รายงานตรวจ sync อย่างเดียว — DTH-Sync — ไม่มี PR
- หลักฐานเฟส 1 ไม่มีโค้ดและไม่มี PR เอเจนต์ `bc-c92898f8` — DTH-Dev — ป้ายเมนูสูงกว่าแท็บโหมด 6px ทั้ง `main` ของฟอร์กและ upstream `9a9534b27` สาเหตุ `crates/ui-egui/src/chrome/mode_bar.rs` `show` วาด `menu_bar_ui` ใน Row ตามขนาดเนื้อหา นอก `Bar(BarKind::Tool)` ที่ถือแท็บ (control padding แท็บข้อความปักป้ายไว้บนสุด craft-libs `tab.rs:295`) ตัวอักษรแท็บใหญ่กว่า 0.5pt (`TypeRole::Body` 13pt เทียบเมนู Label 12.5pt) ฮาร์ดโค้ดใน craft-libs (`tab.rs` 343-348, `menu/bar.rs` 108)
- ตรวจในแอปจริงของ DTH-Guard เสร็จแล้ว — DTH-Guard — `docs/security/AUDIT-2026-12.md` สาขา `cursor/pdf-untrusted-audit-b106` คอมมิต `67a047fb9` ไม่มี PR เทส `audit_runtime` ผ่าน 7/7
- การตัดสินใจ 2026-12-01: ถ้าสาขา Claude ต้องแก้ DTH-Sync เปิด `sync/upstream-2026-12` จากสาขานั้น และไม่แก้สาขา Claude เพราะเจ้าของยังทำในเครื่อง — PM
- การตัดสินใจ 2026-12-01: ลำดับแก้ B (QR-001) กับ Medium ที่ยืนยันแล้ว PM จัดเมื่อมีผลในแอป ข้อที่ยืนยันไม่ได้ไม่แก้ — PM
- การตัดสินใจ: ตัดแก้ B (QR-001) ออกจากคิว ปรับเป็น Low ถ้าเปิดสแกนเนอร์ในอนาคตต้องเปิดลิงก์ผ่าน `document_url` พร้อมหน้าต่างยืนยัน — PM
- การตัดสินใจ: JS-002, PATH-003, UI-004, EMB-005 แก้รวมใน PR โหมดปลอดภัยเดียวโดย DTH-Dev คอมมิตละหนึ่งข้อ แต่ละข้อมี regression test จากไฟล์ repro และเทส `audit_runtime` สาขา `cursor/pdf-untrusted-audit-b106` พร้อมเทสว่าสคริปต์คำนวณของฟอร์มยังทำงาน DTH-Guard ตรวจความปลอดภัยก่อน merge และตัด PATH-003 ออกจากคิวของตัวเอง CRYPT-006 กับ DOS-007 ทำทีหลัง PR โหมดปลอดภัยเริ่มเมื่อ PM ยืนยันว่าเจ้าของอนุมัติ อยู่หลัง merge #59 และก่อนเฟส 1 เว้นแต่ sync มาก่อนคำตอบเจ้าของ — PM
- การตัดสินใจ: DTH-Guard ทำ fix A ให้จบก่อน — PM
- การตัดสินใจ: เฟส 1 แก้ตำแหน่งอย่างเดียว โดยย้าย `menu_bar_ui` เข้า `Bar` เป็น PR เล็กหนึ่งใบ ไม่เปลี่ยน craft-libs rev และไม่แตะ `fonts.rs` ส่วนต่าง 0.5pt เป็นข้อจำกัดของ craft-libs ยังไม่ทำ จัดรวมกับรายการ craft-libs rev ที่รอเจ้าของ — PM
- การตัดสินใจ: ลำดับคืองานโหมดปลอดภัยก่อน (หลัง merge #59 และเจ้าของอนุมัติผ่าน PM) เฟส 1 หลังสาขา upstream ของ Claude เข้ามา ถ้า sync มาก่อนที่เจ้าของจะตอบ เฟส 1 ไปก่อนได้เพราะคนละไฟล์ — PM
- การตัดสินใจ: รายการ CHANGELOG ของ #60 บันทึกใน #60 ไม่ใส่ใน #59 — PM

### กำลังทำ

- โหมดปลอดภัย (safe mode) เปิดเป็นค่าเริ่มต้น: JS-002 บล็อกที่ `Host::request` เท่านั้น (รวม XFA LaunchUrl/Print/OpenAttachment; XFA ไม่มี Submit/Mail), PATH-003 ถามทั้งเส้นทางสัมพัทธ์ symlink และเส้นทาง Windows (`..`, UNC, drive-relative) โดยโชว์ real path, UI-004 และ EMB-005 ใช้ของ `main` (ไม่ได้แก้ซ้ำใน PR นี้) สคริปต์คำนวณฟอร์มยังทำงาน — DTH-Dev — [#64](https://github.com/namkangwaan/DocCraftTH/pull/64) merge แล้ว
- fix A แก้เฉพาะ `Cargo.lock` 12 บรรทัด (`curve25519-dalek` 5.1.0, `url` 2.5.9, `form_urlencoded` 1.2.3) ไม่เปลี่ยน craft-libs rev, `Cargo.toml`, หรือ toolchain — DTH-Guard — [#60](https://github.com/namkangwaan/DocCraftTH/pull/60) สาขา `cursor/rustsec-url-dalek-496c`
- บันทึกสถานะนี้ — DTH-Dev — [#59](https://github.com/namkangwaan/DocCraftTH/pull/59)

### รอเจ้าของโปรเจกต์ตัดสิน

- craft-libs rev `6afe03f5b` (rebuild ครั้งใหญ่) และส่วนต่างขนาดตัวอักษรแท็บ 0.5pt ที่เป็นข้อจำกัดของ craft-libs ยังไม่ทำ — เจ้าของ
- merge ของ sync PR ในอนาคต — เจ้าของ
- ไฟล์ไทยที่ชนในสาขา Claude ทีละไฟล์ — เจ้าของ
- merge [#60](https://github.com/namkangwaan/DocCraftTH/pull/60) หลังเจ้าของทดสอบผ่านพรีวิวแล้วอนุมัติ — เจ้าของ
- merge PR โหมด safe-by-default หลัง DTH-Guard ตรวจความปลอดภัย — เจ้าของ (การเริ่มงานได้รับอนุมัติแล้ว)
- ทุกการ merge รวม #59 หลัง CI — เจ้าของ
- release, full rebuild, installer เฉพาะเมื่อเจ้าร้องขอ — เจ้าของ (2026-12-17 เจ้าของให้ข้ามการทดสอบผ่านเว็บแอป เพราะมีผู้ใช้น้อย ตรวจด้วยเทสและ CI แทน)

### รอ PM ตัดสิน

- ลำดับงานหลัง fix A — PM
- อนุมัติ cloud agent ใหม่ — PM
- หยุดงานเมื่อโคว่ารายวันใกล้เต็ม — PM

### ยังไม่ดำเนินการ (ทำเมื่อร้องขอ)

- เฟส 1 จัดแนวแถบเมนู — พัก: ย้าย `menu_bar_ui` เข้า `Bar` ไม่แก้ความต่าง 2.5px ต้องรอเจ้าของตัดสินเรื่อง craft-libs — เจ้าของ
- ตัดฟอนต์ซ้ำในตัวเลือกฟอนต์เอกสาร (คง Sarabun กับ Noto Sans Thai, ตัด Prompt กับ Mitr) รอผลทดสอบฟอนต์ UI — ยังไม่มอบหมาย
- เลือกฟอนต์ UI รอผลทดสอบเดียวกัน — ยังไม่มอบหมาย
- upstream sync รอสาขา Claude และคำตัดสิน craft-libs — DTH-Sync
- ตรวจสาขา Claude แล้วเปิด sync PR พร้อม CHANGELOG, README, HANDOFF และลิงก์พรีวิวเว็บแอป — DTH-Sync — `sync/upstream-2026-12`
- เทสที่แกว่ง `script_dialog::review13_ui_tests::non_active_comparison_document_completes_native_script` — ยังไม่มอบหมาย — ล้มครั้งหนึ่งบน Windows CI ของ #59 ผ่านบน `main` และ #60 ไม่แก้ใน PR โหมดปลอดภัย
- CRYPT-006 (RC4) กับ DOS-007 (decode budget 256 MiB) ทำทีหลัง — ยังไม่มอบหมาย
- ประเมิน RUSTSEC-2023-0071 (`rsa` มีอยู่เดิม ต้นทางยังไม่แก้) ที่เหลือหลัง `cargo audit` ของ #60 — DTH-Guard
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
- ทำซ้ำไม่ได้: QR-001 ไฟล์สแกนเนอร์ไม่ได้ถูกคอมไพล์เข้ามา (ไม่มี `mod`) จึงปรับเป็น Low PM ตัดแก้ B ออกจากคิวแล้ว ถ้าจะเปิดสแกนเนอร์ในอนาคตต้องเปิดลิงก์ผ่าน `document_url` พร้อมหน้าต่างยืนยัน
- โหมดปลอดภัย: สคริปต์ฟอร์มยังทำงาน (`/CO` ลำดับคำนวณ, รูปแบบตัวเลข, ตรวจวันที่) ปิด JavaScript ทั้งหมดทำให้คำนวณพัง จึงใช้ทางนั้นไม่ได้ บล็อกคำขอที่ออกนอกเอกสาร (`LaunchUrl`, Submit, เปิดไฟล์, พิมพ์) ที่ `Host::request` (`crates/js/src/host.rs:75`) UI-004, PATH-003, EMB-005 เลี่ยงจุดนี้ได้ ต้องมีตัวกันแยกที่ `open_bytes`, `open_remote_link`, `present_portfolios`
- แก้ A เปิดแล้วเป็น [#60](https://github.com/namkangwaan/DocCraftTH/pull/60) สาขา `cursor/rustsec-url-dalek-496c` ยังไม่ merge CI ยังไม่ผ่าน แก้เฉพาะ `Cargo.lock` ไม่เปลี่ยน craft-libs rev, `Cargo.toml`, หรือ toolchain README ไม่เปลี่ยน `cargo audit` เหลือ RUSTSEC-2023-0071 (`rsa`) ให้ DTH-Guard ประเมินแยก
- PM ตัดสินแล้ว: JS-002, PATH-003, UI-004, EMB-005 อยู่ใน PR โหมดปลอดภัยใบเดียวของ DTH-Dev คอมมิตละหนึ่งข้อ พร้อม regression test จากสาขา `cursor/pdf-untrusted-audit-b106` และเทสสคริปต์คำนวณของฟอร์ม DTH-Guard ตรวจก่อน merge และตัด PATH-003 ออกจากคิวของตัวเอง ลำดับคือ merge #59 แล้ว PR นี้เมื่อ PM ยืนยันว่าเจ้าของอนุมัติ แล้วเฟส 1 หลังสาขาของ Claude เว้นแต่ sync มาก่อนคำตอบเจ้าของ CRYPT-006 กับ DOS-007 ทำทีหลัง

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

สถานะ: หลักฐานครบแล้ว (2026-12-01) ยังไม่แก้โค้ด ไม่มี PR เอเจนต์ `bc-c92898f8`

- ป้ายเมนูสูงกว่าแท็บโหมด 6px ทั้ง `main` ของฟอร์กและ upstream `9a9534b27`
- สาเหตุอยู่ที่ `mode_bar.rs` `show` และขนาดตัวอักษรที่ฮาร์ดโค้ดใน craft-libs ดูรายการงาน
- PM ให้แก้เฉพาะตำแหน่ง โดยย้าย `menu_bar_ui` เข้า `Bar` ไม่เปลี่ยน craft-libs rev และไม่แตะ `fonts.rs`
- **ลองแล้ว 2026-12-17 (DTH-Dev): ย้าย `menu_bar_ui` เข้า body ของ `Bar` ไม่ช่วย** วัดตำแหน่งตัวอักษรที่วาดจริง ป้ายเมนูต่ำกว่าตัวอักษรแท็บ 2.5px ทั้งก่อนและหลังย้าย (ตัวเลข 6px เดิมคือความสูงของปุ่มเมนู ไม่ใช่ตัวอักษร) และเมนูกับช่องค้นหาทับกันที่ความกว้างต่ำสุด เพราะ body ของ `Bar` เป็นแถวเลื่อนไม่จำกัดความกว้าง `MenuBarUi` จึงไม่พับชื่อเมนู สาเหตุคือตัวอักษรแท็บชิดบนใน craft-libs ต้องแก้ที่ craft-libs (ยังไม่อนุมัติ) หรือเลื่อนตำแหน่งเองซึ่งขึ้นกับค่าวัดของ rev ปัจจุบัน ไม่ได้ commit โค้ด ยกให้เจ้าของตัดสิน
- ทำหลังสาขา upstream ของ Claude เว้นแต่ sync มาก่อนคำตอบเจ้าของเรื่องโหมดปลอดภัย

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
