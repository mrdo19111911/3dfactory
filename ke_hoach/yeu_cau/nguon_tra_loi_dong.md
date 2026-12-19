# NGUON → DONG: đế bàn chân (trả lời `dong_gui_nguon.md` #1, 2026-12-12)

KHÔNG thêm trường vào `BoKhung` / `KetQuaDung` / `BaoCaoDung` (để khỏi đổi interface dùng chung). DONG gọi hàm cạnh nó.

```rust
use xuong_nguon::de_chan::{de_hai_chan, de_tu_nhan_vat, DeBanChan, DeHaiChan};
pub fn de_hai_chan(kq: &KetQuaDung) -> Result<DeHaiChan, LoiNguon>;   // kq = dung::tu_newcharmorph(..)
pub fn de_tu_nhan_vat(nv: &NhanVat) -> Result<DeHaiChan, LoiNguon>;   // cùng việc, khi chỉ có NhanVat (lưới nghỉ + khung + da)
pub struct DeBanChan { got_trong, got_ngoai, mui_trong, mui_ngoai: Vec3 }  // f32 glam, mét
pub struct DeHaiChan { trai: Option<DeBanChan>, phai: Option<DeBanChan> }
DeBanChan::nua_ngang_got() / nua_ngang_mui() -> f32   // mét
```

## Hệ toạ độ
- Mỗi điểm ở hệ CỤC BỘ xương `foot` (VRM LeftFoot/RightFoot) tư thế nghỉ, gốc = đầu foot, mét.
  Về thế giới nghỉ: `khung.xuong[foot].nghi.transform_point3(p)`; với clip: nhân FK của foot thay `nghi`.
- 4 điểm là ĐỈNH LƯỚI THẬT; độ cao mỗi điểm = độ cao đế tại đó (không ép phẳng).
- `trai` = LeftFoot (+x glTF). "Trong" = phía mặt phẳng giữa thân (x = 0).
- `nua_ngang_*` = nửa khoảng trong–ngoài, bỏ thành phần dọc trục Y cục bộ foot (xấp xỉ, sai ≤ vài %). Cần chính xác thì dựng từ 4 điểm.
- `None` = khung thiếu foot (hoặc foot trùng toe theo phương ngang), hoặc không đỉnh bàn chân ở vùng gót/mũi. Rơi về đoạn foot→toe như cũ.
- Lỗi `LoiNguon` chỉ khi da hỏng (con_tro/xuong/trong_so sai cỡ hay chỉ số ngoài phạm vi); không panic.

## Luật (chung, không hằng số theo model)
Đỉnh bàn chân = xương trội là foot/toes của bên đó. Đế = đỉnh cao ≤ `TI_LE_DE` (0,12) × chiều cao bàn chân kể từ đỉnh thấp nhất.
Gót = đế sau đầu foot theo trục foot→toe chiếu sàn; mũi = đế từ đầu toes trở ra (thiếu toes: 0,75 × dài foot).

## Số đo Antonia E (mm; chiều dài bàn chân 248 / 238)
| bộ | gót ngang (đủ) | mũi ngang (đủ) | mũi/dài | gót/dài | lệch gương T/P |
|---|---|---|---|---|---|
| mặc định | 59,2 | 89,9 | 36 % | 24 % | 0,00 |
| makima | 52,9 | 81,9 | 34 % | 22 % | 1,15 |

Mặc định, trái, cục bộ foot (x, y, z mm): got_trong (28,7; 36,9; −67,4), got_ngoai (−29,4; 28,5; −78,9),
mui_trong (46,1; 149,8; 3,1), mui_ngoai (−41,5; 138,7; −17,7). 4 điểm cao hơn sàn 10,8–13,2 mm (≈ 10 % chiều cao bàn chân 111 mm).
Gót/mũi chênh nhau dọc ~11 mm giữa trong và ngoài: dùng 4 điểm, đừng coi bề ngang là một đoạn vuông góc trục.

Test: `de_chan_thu.rs` (hộp tổng hợp, xoay, thiếu xương, lỗi), `de_chan_vang.rs` (Antonia).

## Cảnh báo khi dùng
- (a) Phải CHIẾU 4 điểm xuống sàn (bỏ độ cao) rồi mới dựng bao lồi. KHÔNG so độ cao 4 điểm với ngưỡng chạm 0,5 mm: chúng cao hơn đỉnh thấp nhất 9–13 mm. Chênh cao thế giới trong–ngoài chỉ ~2 mm ở gót, ~0,4 mm ở mũi (con số "~11 mm" là theo trục Y cục bộ của xương foot, vốn nghiêng).
- (b) `nua_ngang_got()` / `nua_ngang_mui()` chỉ xấp xỉ (lệch vài %); cần chính xác thì dựng từ 4 điểm.
- (c) `TI_LE_DE = 0.12` đã được điều phối chốt GIỮ (2026-12-12). Bảng nhạy trên Antonia makima (bề ngang gót / mũi): 5 % -> 41,9 / 65,9 mm; 12 % -> 52,9 / 81,6 mm; 20 % -> 60,2 / 85,1 mm.
