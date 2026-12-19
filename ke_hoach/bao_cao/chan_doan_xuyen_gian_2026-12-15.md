# Chẩn đoán xuyên/giãn `ba_bo` sau căn cứng (2026-12-15)

Lượt này chỉ đo. Không sửa `src/`, `Cargo.toml`, test cũ hay ngưỡng. Chỉ dùng 3 bộ `vay_xanh_mu`, `do_chien`, `bo_cong_so` trên thân Antonia.

## File đo (đều `#[ignore = "chẩn đoán xuyên/giãn sau căn cứng"]`, không assert ngưỡng)

| File | Dòng | Việc |
|---|---|---|
| `crates/xuong-vai/tests/chung_xg/mod.rs` | 186 | Phụ trợ. `mac_cu` là đường mặc CŨ, giống bản sao lưu `mac_nghi`. `chay_bo` chạy dáng nghỉ + 6 tư thế qua đúng các bước của `phien::chay_nhieu` nhưng **giữ đỉnh cuối** từng mảnh. Thêm vùng thân (xương chính của đỉnh thân gần nhất), phân vị, cạnh giãn nhất. |
| `tests/chan_doan_xuyen_gian.rs` | 104 | Câu 1–3: đường cũ và mới, từng mảnh × giai đoạn. |
| `tests/chan_doan_can_cum.rs` | 176 | Câu 4: căn theo từng mảnh, thử V0–V4. |
| `tests/chan_doan_xoay_giay.rs` | 115 | Câu 5: xoay ống giày theo cẳng chân. |

Số liệu và log nằm ở `_thu/vai/lech_ao/`: `xuyen_gian.csv/.log`, `can_cum.csv/.log`, `xoay_giay.log`.

**Kiểm chéo:** bộ chạy trong test cho ra **trùng khớp** tổng của `ba_bo`:
- cũ: váy 0 / 0 / 109,1; đồ chiến 0 / 0 / 48,7; công sở 1 / 1,83 / 3409,3;
- mới: 214 / 34,75 / 30,5; 0 / 0 / 2604,8; 30 / 9,34 / 1783,7.

(Mỗi bộ ghi theo thứ tự: đỉnh xuyên / xuyên max mm / giãn %.)

Lưu ý: các cột per-đỉnh của mảnh Rong dùng lưới proxy dựng lại, **chưa qua `day_dep`**. Vì vậy cột kc < 0 thô của Rong có thể > 0 trong khi số chính thức vẫn bằng 0.

Chạy lại:
```
bash /d/single-person-v4/xuong/_thu/vai/cargo_2khe.sh test --offline -p xuong-vai --release --test chan_doan_xuyen_gian -- --ignored --nocapture   # ~250 s
bash /d/single-person-v4/xuong/_thu/vai/cargo_2khe.sh test --offline -p xuong-vai --release --test chan_doan_can_cum -- --ignored --nocapture      # ~260 s
bash /d/single-person-v4/xuong/_thu/vai/cargo_2khe.sh test --offline -p xuong-vai --release --test chan_doan_xoay_giay -- --ignored --nocapture    # ~75 s
```

Sự cố hạ tầng: thư mục khoá `_thu/vai/khoa` bị ai đó xoá giữa chừng, khiến `cargo_2khe.sh` chờ mãi. Đã tạo lại thư mục này (chỉ `mkdir`).

## 1. Váy `vay_xanh_mu`: giả thuyết "cũ = 0 vì treo cách ~17 cm" → ĐÚNG với mảnh gây xuyên

**Đường CŨ** (|kc| p50 / min, mm):

| giai đoạn | Object_28 (Rong, thân váy) | Object_29 (Cung, "mao") |
|---|---|---|
| nghỉ | 165 / 5,0 | 126 / 5,0 |
| A | 143 / 5,0 | 113 / 5,0 |
| T | 161 / 5,0 | 126 / 4,9 |
| gio_tay_160 | 161 / 3,9 | 128 / 1,5 |
| squat | 132 / −3,4 thô (6 đỉnh) | 126 / 5,0 |
| ngoi | 111 / −0,9 thô | 126 / 5,0 |
| cui_40_quay_70 | 139 / −14,5 thô (19 đỉnh, spine.003) | 132 / 1,0 |

- Object_29 **không bao giờ chạm thân**: min ≥ 1,0 mm ở cả 6 tư thế. Vì vậy 0 xuyên là chuyện đương nhiên, không phải nhờ đường cũ làm tốt.
- Object_28 có chạm nhẹ ở dạng thô, nhưng `day_dep` dọn sạch, nên số chính thức là 0 ở cả hai đường.

**Đường MỚI:** cả 214 đỉnh xuyên đều thuộc **Object_29 (Cung)**. Object_28 vẫn 0 xuyên chính thức.
- **Xuyên có sẵn ngay ở dáng nghỉ sau khi mặc:** 32 đỉnh ở vùng `head`, cao trung bình 94 % thân, sâu 5,46 mm. Đúng 32 đỉnh này lặp lại ở mọi tư thế.
  - `CungTheo` không đẩy ra: log ghi "sâu sau khớp 0,0 mm, đẩy 0 vòng". Trường đẩy (`KcLuoi`) không thấy đỉnh nằm sâu, trong khi thước đo (`KcHop`) đo được −5,5 mm.
- **Xuyên sinh thêm khi chuyển tư thế:**
  - A: 74 đỉnh (head 32, upper_arm.L 26, upper_arm.R 10, spine.003 6), max 10,8 mm.
  - gio_tay_160: 214 đỉnh (upper_arm.L 102, shoulder.L 51, head 32, spine.003 21), max 34,7 mm, ở 71 % cao thân. `CungTheo` đẩy 16,2 mm sau 32 vòng mà vẫn sâu.
  - Tức là: mảnh Cung đặt cứng nay nằm sát vai/tay; tay giơ lên thì đâm vào nó.
- Giãn 109 → 30,5 % đều do Object_28 (Rong) ở tư thế squat (giãn lưới hiển thị).

## 2. Đồ chiến `do_chien`: giãn 2604,8 % ở squat

- **Mảnh gây ra: Object_16** (1 732 đỉnh, "equipment"). Đường cũ xếp nó là **Rong** (squat chỉ giãn 4,5 %); đường mới xếp **Om**.
  - Cạnh tệ nhất dài 1,9 mm lúc nghỉ, thành 50,0 mm ở squat.
  - Hai đầu cạnh nằm trên hai vùng thân khác nhau: **thigh.L** và **spine.001**, ở 34,6 % cao thân (nếp háng).
  - Da của mảnh ở hai đầu **cùng là spine.001**.
- **Cùng kiểu, cũng mới chuyển sang Om:**
  - Object_40 (cũ Cung): giãn thô 3065 % (1,5 → 48,3 mm), vùng thigh.R / spine.001, da thigh.R / thigh.R;
  - Object_15 (cũ Cung): 1331 % (3,4 → 58,5 mm), thigh.L / gốc.
  - Ở tư thế ngoi, Object_16 giãn 1899 %.
- **Kết luận theo số:**
  - Không phải lỗi "bám da sai vùng" ở dáng nghỉ: p50 lúc nghỉ chỉ 5,0–5,3 mm.
  - Không phải lỗi chuyển trọng số: hai đầu cạnh cùng một xương nên LBS không thể tách chúng xa nhau.
  - Đây là **mảnh Om vắt qua nếp gập háng**: khi đùi áp vào bụng, hai đỉnh kề nhau rơi về hai mặt thân khác nhau. Bước gây tách nhiều khả năng là bám mặt hoặc đẩy trong `BamOm`; đó là suy luận, cần thử tắt bám mặt để xác nhận.
- **Cơ chế này có từ trước:**
  - `bo_cong_so` ở đường cũ đã có Object_336 giãn 3409 % (1,5 → 52,4 mm, thigh.L, da spine.001).
  - Đường mới có Object_335 1784 % (thigh.R / spine.001) và Object_329 2062 % thô.

  Căn cứng không tạo ra lỗi này. Nó chỉ chuyển thêm mảnh từ Rong/Cung sang Om, nên các mảnh đó rơi vào lỗi.
- **So với đường cũ:** 48,7 % cũ đến từ **Object_4** (Om, 72 đỉnh, squat 7,8 → 10,6 mm). Ở đường mới Object_4 là Cung, giãn 0.

## 3. Công sở `bo_cong_so`: 30 đỉnh xuyên

Tất cả thuộc **giày Object_333 (Cung)**, và **chỉ ở squat**.
- Vùng thân: thigh.L 12, foot.L 8, foot.R 5, toe.L 3, còn lại 2. Cao trung bình 21,9 % thân. Sâu nhất 9,34 mm ở 6,9 % cao.
- `CungTheo`: sâu sau khớp 20 mm, đẩy 25,3 mm sau 32 vòng mà chưa hết.
- Đường cũ: giày cách 98 mm, min 1,0 mm, nên không chạm.

Gốc lỗi: `can_giay` đưa đôi giày cao 0,52 m về sát chân. Khi squat, đùi gập xuống miệng ống giày và cẳng chân xoay trong một khối cứng.

## 4. Căn theo từng mảnh (luật chung, mô phỏng trong test)

Các ứng viên dời cho mỗi mảnh sau khi co:
- `0`: không dời;
- `d0`: dời chung cả bộ (= `can_ca_bo`);
- `d0+r`: thêm `r = uoc_doi_cung` tính riêng trên mảnh, khoá y nếu mảnh chạm sàn.

Các phương án:
- V0: tất cả không dời;
- V1: tất cả dời chung (= src hiện tại);
- **V2: mỗi mảnh chọn giữa `0` và `d0`, lấy cái có |kc| p50 của chính mảnh nhỏ hơn**;
- V3: chọn trong cả 3 ứng viên;
- V4: như V3 nhưng chỉ nhận `r` khi |r| ≤ 10 cm.

Gom cụm theo hộp bao chồng nhau không tách được nhóm: váy 1 cụm, công sở 2, đồ chiến 6. Vì vậy đơn vị nên là **mảnh**.

TONG |kc| p50/p95 (mm) sau phần còn lại của `mac_nghi`:

| bộ | V0 | V1 (src) | **V2** | V3 | V4 |
|---|---|---|---|---|---|
| váy | 138,6/330 | 34,8/331 | **34,8/331** (= V1) | 36,6/332 | 36,6/332 |
| đồ chiến | 5,5/36 * | 5,6/135,7 | **5,4/25,1** | 5,2/74,5 | 5,2/24,3 |
| công sở | 17,2/161,5 | 6,1/71,1 | **6,1/71,1** (= V1) | 6,3/87,3 | 6,3/87,3 |

\* V0 đồ chiến loại 4 mảnh hỏng.

Mảnh có yêu cầu cứng (p50/p95 mm, loại):

| mảnh | cũ | V1 | **V2** | V4 |
|---|---|---|---|---|
| Object_44 | Cung 6,6/11,9 | Cung 78,4/86,9 | **Om 5,9/9,8** | Om 5,4/8,9 |
| Object_17 | Cung 28,0/43,0 | Cung 110,4/144,9 | **Cung 28,0/43,0** | Cung 28,0/43,0 |
| Object_4 | Om 5,6/14,1 | Cung 27,2/65,2 | Cung 12,9/49,3 | Cung 5,8/13,9 |

Số `ba_bo` của V2 và V1 **trùng nhau** (đỉnh xuyên / max mm / giãn %):
- váy 214 / 34,75 / 30,5;
- đồ chiến 0 / 0 / 2604,8;
- công sở 30 / 9,34 / 1783,7.

V2 sửa được độ lệch nhưng không động tới các lỗi ở mục 1–3.

V3 **nguy hiểm**:
- Mảnh bị loại vì hỏng tự "nhảy" về thân: Object_42 dời x +36,8 cm, Object_55 dời x −44,4 cm.
- `ba_bo` của đồ chiến thành 5 đỉnh / 4,72 mm / **4364 %**; công sở 32 / 9,39 / **3419 %**.

V4 tốt nhất cho đồ chiến, nhưng làm hỏng áo trên công sở: Object_335 từ 5,2/10,7 thành 5,7/**182** mm. Lý do là p50 trước khi mặc tốt hơn, nhưng sau `tu_the` tay áo lại lệch. **Chưa chạy 6 tư thế cho V4.**

**Đề xuất: luật V2.**
- Sửa `src/can_cung.rs` thêm khoảng 20 dòng: sau khi ước `d0`, với từng mảnh so p50 |kc| tại `0` và tại `d0`, mảnh nào `0` tốt hơn thì giữ nguyên chỗ. Chi phí thêm 2 × N lượt truy vấn kc.
- Sửa `src/mac_nghi.rs` khoảng 3 dòng để in ra stderr những mảnh giữ nguyên chỗ. File này đang có agent khác sửa, cần phối hợp.
- Thêm một test giả: bộ có 1 mảnh lệch 15 cm và 1 mảnh đã đúng chỗ.
- Rủi ro:
  - Khi p50 hai ứng viên gần nhau (Object_4: 26,6 so với 30,2), mảnh có thể tách khỏi nhóm.
  - Phương án "trễ" (chỉ giữ `0` khi tốt hơn hẳn, ví dụ ≤ 0,5 lần) chưa thử. Với Object_4 nó sẽ chọn d0, ra 27,2 mm.

## 5. Xoay ống giày theo cẳng chân

Giày công sở:
- Mắt cá là foot.R/L, cha là shin.R/L.
- Góc giữa ống giày và cẳng: 9,2° và 11,5°.
- Tâm lát giày ngang mắt cá lệch xz so với mắt cá **6,2 và 7,7 cm**.

| phương án | nghỉ, trước đặt cứng p50/p95 | kc < 0 | nghỉ sau `CungTheo` p50/p95 | `ba_bo` giày (xuyên squat / max) |
|---|---|---|---|---|
| gốc | 47,2/90,0 | 0 | 47,2/90,0 | 30 / 9,34 mm |
| xoay (quanh lát mắt cá) | 45,1/77,6 | 264 (−47 mm) | **106,4/154,9** | 1 / 2,64 mm |
| xoay + dời về xz mắt cá | 18,4/65,0 | **2 927/5 777 (−48,5 mm)** | **109,0/153,9** | 1 / 0,37 mm |

Diễn giải:
- Xoay cứng làm ống giày cắm vào chân, vì ống hẹp hơn hoặc lệch so với bắp chân Antonia. Một nửa số đỉnh nằm trong thân.
- Sau đó `CungTheo` đẩy cả chiếc ra khoảng 6 cm, nên p50 lúc nghỉ **xấu đi** từ 47 lên 106–109 mm.
- Xuyên ở squat giảm chỉ vì giày bị đẩy ra xa, không phải vì giày vừa hơn.

**Không đề xuất** xoay cứng.
- Nếu vẫn làm: phải chọn phép tốt hơn theo p50 **đo sau `CungTheo`**. Với giày này, luật đó sẽ loại phép xoay.
- Muốn giày vừa thì cần co giãn ngang ống (biến dạng không cứng), tức là việc khác.
- Ủng đồ chiến thấp (0,24 m), lát ngang mắt cá có < 10 đỉnh nên luật tự bỏ qua; số không đổi (15,9/42,2, 0 xuyên).

## Ghi chú nhỏ
- Dòng in "Om/Rong/Cung" trong `chan_doan_can_cum` luôn ra 0/0/0 vì so sai hoa/thường. Số đếm loại từng mảnh in đúng ở cột loại.
