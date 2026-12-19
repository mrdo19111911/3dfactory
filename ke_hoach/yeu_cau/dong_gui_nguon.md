# Yêu cầu DONG → NGUON (từ mục DONG-8.1, 2026-12-12)

| # | yêu cầu | lý do | DONG làm tạm |
|---|---|---|---|
| 1 | Cấp **bề ngang đế bàn chân** lấy từ lưới thật, kèm trên khung dựng từ `tu_newcharmorph` (`BoKhung`). Đề nghị: 4 điểm đế mỗi bàn chân — gót trong, gót ngoài, mũi trong, mũi ngoài — trong hệ cục bộ của xương `foot` (mét). Cách rẻ hơn, chấp nhận được: nửa bề ngang ở gót và ở mũi | Khung hiện chỉ có `foot → toe`. Thước trọng tâm (8.1) coi đế là một đoạn thẳng, bề ngang = 0. Hệ quả: (a) không thấy lệch ngang ở `dung_nghi`, `tho`, `ngoi` (chỉ chấm theo trục trước–sau); (b) chấm `quay_nguoi` khắt hơn thật, vì bao lồi 2D của đế chân đang chạm bị xẹp thành đoạn | Đế = đoạn `foot → toe`, bề ngang 0. Giữ nguyên chuẩn 0 mm trong bao lồi (eps 1e-3 mm). Không bịa số bề ngang |

Không chặn 8.1: biên bản `DONG-8.1.toml` đã "đạt" với bề ngang 0. Yêu cầu này chỉ để chấm đúng hơn.

## Interface đề nghị

Thêm vào `BoKhung` (hoặc cạnh nó), mỗi bên trái/phải một bộ, tên tiếng Việt không dấu:

```rust
/// Đế bàn chân, hệ cục bộ xương foot (gốc = đầu foot, mét, theo tư thế nghỉ).
pub struct DeBanChan {
    pub got_trong: [f64; 3],
    pub got_ngoai: [f64; 3],
    pub mui_trong: [f64; 3],
    pub mui_ngoai: [f64; 3],
}
// BoKhung { ..., de_trai: Option<DeBanChan>, de_phai: Option<DeBanChan> }
```

- Đơn vị: mét. Hệ toạ độ: cục bộ xương `foot` ở tư thế nghỉ của khung (cùng hệ `nghi` đang dùng cho FK). DONG tự đổi sang thế giới bằng FK của clip.
- Cách lấy: điểm thấp nhất của lưới bàn chân quanh gót và quanh mũi, chia trong/ngoài theo trục ngang của bàn chân. Đề nghị lấy lúc đứng nghỉ, bàn chân phẳng trên sàn.
- `Option`: khung giả hoặc khung thiếu dữ liệu để `None`, DONG tự rơi về đoạn `foot → toe` như bây giờ (không đổi hành vi).
- Nếu chỉ cấp nửa bề ngang: `nua_ngang_got`, `nua_ngang_mui` (mét), đối xứng quanh trục `foot → toe`. DONG dựng 4 điểm từ đó.

## DONG sẽ dùng thế nào

1. `than_trong_tam.rs`: thay đế đoạn thẳng bằng bao lồi 2D của 4 điểm mỗi chân đang chạm ("chạm" = có khai chạm VÀ cao ≤ 0,5 mm). Một chân chạm: bao lồi 4 điểm. Hai chân chạm: bao lồi 8 điểm.
2. `dung_nghi`, `tho`, `ngoi` (tới lúc chạm ghế): thêm chấm theo trục ngang (hiện chỉ có trục trước–sau `tt_z`), vẫn 0 mm.
3. `quay_nguoi`: `tt_2d` đo với bao lồi có bề ngang thật. Dự kiến bớt khắt, không nới ngưỡng 0 mm.
4. Sau khi có dữ liệu: chạy lại `do_dong_that` 7/7 và ghi số mới vào biên bản; nếu có động tác mới FAIL thì báo, không nới ngưỡng.
5. `di_bo`, `chay` vẫn miễn (thăng bằng động); `thu_bien_do` vẫn chưa áp.
