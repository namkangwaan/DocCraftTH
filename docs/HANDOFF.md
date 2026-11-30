# บันทึกส่งต่องาน (Handoff)

ไฟล์นี้เป็นที่เดียวที่บอทและเอเจนต์อัปเดตสถานะโปรเจกต์เมื่อจบแต่ละเฟส
อ่านทั้งไฟล์ก่อนเริ่มงาน คู่กับ [`TEAM-RULES.md`](TEAM-RULES.md)

## Current status

- **Current phase:** Phase 0 (กฎทีมและบันทึกส่งต่องาน), in review
- **Open PRs:** [#59](https://github.com/namkangwaan/DocCraftTH/pull/59) — กฎทีมและบันทึกส่งต่องาน (open)
- **Decisions pending:**
  - Owner decides: merge of [#59](https://github.com/namkangwaan/DocCraftTH/pull/59)
  - Owner decides, for the next upstream sync: craft-libs rev bump `0a6e42b8` → `6afe03f5` (ไม่ทำในเฟสนี้)
- **Next work:** Phase 1 menu bar alignment, in progress; then safe-by-default mode, pending DTH-Guard's in-app verification

## วิธีอัปเดต (How to update)

- เมื่อจบแต่ละขั้น (phase, fix, sync, หรือ report) เอเจนต์ทุกตัวต้องอัปเดตหัวข้อ «Current status» ด้านบนก่อนอย่างอื่น ให้ทั้งสี่ช่องตรงกับความจริงล่าสุด: current phase, open PRs (พร้อมลิงก์), decisions pending (ระบุว่าใครเป็นคนตัดสิน), และ next work
- รายงานที่ไม่มี PR (เช่น DTH-Guard หรือ DTH-Sync) ส่งสรุปให้ DTH-Dev หรือคนที่เปิด PR ถัดไป คนนั้นเป็นผู้บันทึกลง Current status
- อ่านไฟล์นี้ก่อนเริ่มเฟส แล้วทำงานตามเฟสที่ถึงคิวใน «แผนที่ยังไม่เริ่ม»
- เมื่อเฟสจบ ให้เพิ่มรายการใหม่ไว้บนสุดของ «สถานะ» อย่าเขียนทับหรือลบรายการเก่า
- รายการที่จบควรบอกสี่อย่าง: ทำอะไรเสร็จ, ลิงก์ PR, สิ่งที่เจ้าของต้องตรวจบน UI, เฟสถัดไป
- ย้ายเฟสที่เริ่มแล้วออกจาก «แผนที่ยังไม่เริ่ม» มาไว้ใน «สถานะ» แผนที่ยังไม่ถึงคิวให้คงไว้
- งานที่ไม่มีหน้าจอให้กดทดสอบ ให้เขียนว่าไม่ได้เปิดเว็บแอป และตรวจอะไรแทน
- สถานะเฟสเขียนที่ไฟล์นี้เท่านั้น CHANGELOG บันทึกว่าอะไรเปลี่ยน README และเอกสารวิจัยไม่ใช่บันทึกส่งต่องาน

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
