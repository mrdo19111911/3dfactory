# TODOS

## Gói dữ liệu (xuong-goi)

### Báo khi gói trong `xuong/goi/` che một gói mặc định đã đổi

**What:** App báo một dòng khi một gói trên đĩa (`xuong/goi/<loai>/<ma>/goi.toml`) đang thay một gói mặc định cùng mã, mà gói mặc định trong app đã khác bản được chép ra trước đó.

**Why:** Gói trên đĩa luôn thắng gói có sẵn trong app nếu trùng mã. Khi app đổi số mặc định (ví dụ cường độ đèn), bản chép cũ trong `xuong/goi/` vẫn được dùng và không có gì báo. Người dùng thấy số cũ mà không biết vì sao.

**Context:** Phát hiện SC-14 của review kỹ thuật ngày 2026-12-17 (`~/.gstack/projects/xuong/unknown-eng-review-20261217-201500.md`, bản ghi R7; người dùng chọn ghi việc này ở câu D25). Chặng A chép sẵn một bản gói mặc định ra `xuong/goi/`, nên tình huống này có ngay từ lần đổi mặc định đầu tiên. Chỗ bắt đầu: `crates/xuong-goi` (kho biết gói nào là nhúng, gói nào là đĩa). Một cách làm: lúc chép, ghi kèm dấu của gói nhúng (ví dụ mã băm nội dung) vào tệp chép; lúc mở, gói đĩa có dấu khác gói nhúng hiện tại thì báo một dòng. Cách làm chưa chốt.

**Effort:** S
**Priority:** P2
**Depends on:** Chặng A, bước A0 (kho gói) xong.

## Completed
