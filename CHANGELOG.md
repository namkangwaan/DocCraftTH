# บันทึกการเปลี่ยนแปลง (CHANGELOG)

การเปลี่ยนแปลงที่น่าสังเกตของ DTHFrame (คลัง DocCraftTH) บันทึกที่นี่ รายการใหม่อยู่บนสุด

ก่อนหน้านี้คลังไม่มีไฟล์ `CHANGELOG.md` บันทึกอัปเดตสั้น ๆ อยู่ใน README หัวข้อ «บันทึกการอัปเดตล่าสุด»
ไฟล์นี้เริ่มจากกฎทีมเฟส 0 เพื่อให้ pull request ถัดไปมีที่อัปเดตตาม [`docs/TEAM-RULES.md`](docs/TEAM-RULES.md)

สถานะของแต่ละเฟสอยู่ที่ [`docs/HANDOFF.md`](docs/HANDOFF.md)
เอกสารใน `docs/research/` ที่ใช้คำว่า handoff เป็นบันทึกงานวิจัย ไม่ใช่บันทึกส่งต่องานของทีม

## 2026-11-30

PR: [#59](https://github.com/namkangwaan/DocCraftTH/pull/59)

### เพิ่ม

- กฎของทีมใน [`docs/TEAM-RULES.md`](docs/TEAM-RULES.md): สาขาละหนึ่งเฟส, build แบบเพิ่มส่วน, การทดสอบผ่านเว็บแอป, การ sync จาก upstream, PDF ที่ไม่น่าเชื่อถือ, ค่าเริ่มต้นของเนื้อหาและฟอนต์, รายการที่ต้องถามเจ้าของก่อน, และเมื่อจบทุกขั้นให้ PR เดียวกันอัปเดต CHANGELOG (พร้อมลิงก์ PR), README เมื่อฟีเจอร์ วิธีใช้ หรือขั้นตอน build เปลี่ยน, และ Current status ใน HANDOFF
- บันทึกส่งต่องานใน [`docs/HANDOFF.md`](docs/HANDOFF.md) เป็นที่เดียวที่บอทและเอเจนต์อัปเดตสถานะเมื่อจบแต่ละเฟส มีหัวข้อ Current status (รวม next work), วิธีอัปเดต, รายการเฟส 0, แผนเฟส 1–3, และรายงานที่ไม่มี PR ของ DTH-Sync (2026-12-01) กับ DTH-Guard
- ย่อหน้าท้าย [`AGENTS.md`](AGENTS.md) และ [`CLAUDE.md`](CLAUDE.md) ที่ชี้ไปที่ `docs/TEAM-RULES.md` และ `docs/HANDOFF.md` โดยไม่แก้ข้อความเดิม
