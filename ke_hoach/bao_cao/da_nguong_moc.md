# Mốc tham chiếu cho ngưỡng P da (2026-12-12) — CHỈ ĐO

Câu hỏi: các bộ da tham chiếu tốt (không phải da của app), đo bằng CHÍNH thước cổng P (17 tư thế chuẩn, 67 ô, 11 chỉ
số, `bang_p.rs`), được bao nhiêu ô? Nếu rig gốc cũng trượt cùng ô thì ngưỡng mới là thứ sai.

Không đổi ngưỡng, cổng, tư thế, golden, code `src/`. Mọi dòng chạy CÙNG một lần, cùng `CauHinhCong::default()` (k = 6,
P không phụ thuộc bộ nền N), cùng 17 tư thế hiện tại (`nam_tay`, `vai_150` mới).

## Cách chạy lại

```
# (b) rig gốc: xuất trọng số gốc Rigify + xương trợ + hệ số DQS (≈ 3 s)
PYTHONPATH=D:\single-person-v4 PYTHONIOENCODING=utf-8 python xuong/vang_py/_moc_tham_chieu.py <SCRATCH>\moc
# (c) A18T: Blender (chỉ đọc models/A18T/A18T.blend) → <SCRATCH>\moc\a18_tho.npz bằng script xuat_a18.py trong scratch,
#     rồi gộp về 54 xương:
PYTHONPATH=D:\single-person-v4 PYTHONIOENCODING=utf-8 python xuong/vang_py/_moc_tham_chieu_a18.py <SCRATCH>\moc
# đo (16 s, release)
MOC_THU_MUC=<SCRATCH>\moc MOC_MD=<SCRATCH>\moc\moc.md cargo test -p xuong-do-da --release --test moc_tham_chieu -- --ignored --nocapture --test-threads=1
```
`<SCRATCH>` = `C:\Users\Ryzen\AppData\Local\Temp\claude\e30642458b71404c\8746f1d7-2962-4242-9739-6253af2fef2b\scratchpad`.
Test: `crates/xuong-do-da/tests/moc_tham_chieu.rs` + `tests/moc_tham_chieu/{gan_goc,nap,bang}.rs` (đều ≤ 300 dòng, `#[ignore]`).

## Các dòng (mốc) và mức "đúng nghĩa"

| mã | là gì | đúng nghĩa tới đâu |
|---|---|---|
| APP | app mặc định (`them_mac_dinh`, LBS) — đối chứng | ra **32/67**, trùng `da_nen_v6.md` → khung đo đúng |
| APP_E | APP + ngón `GOC_GON` (LBS) | ra **48/67**, trùng `da_nen_v6.md`. App tốt nhất có hình sửa = **49/67** (`da_5_2_v6`, crate `xuong-hinh-sua`, KHÔNG chạy lại ở đây vì luật chỉ chạy `-p xuong-do-da`); hình sửa chỉ thêm ô ngoài 18 ô, nên cột APP_E dùng làm "app tốt nhất" cho 18 ô |
| A14 | (a) da Python #14: trọng số `phu14_antonia_f32` (`ra.da_phu`, Python sinh) đặt lên cây #14 Rust (cùng 206 tên/cha; tính xương phụ Rust = Python, `chot_da.rs`) | đúng (trọng số Python thật; tư thế xương phụ bằng Rust đã kiểm trùng Python) |
| AV1 | (a) da Python vòng 1 (`phu_antonia`, 174 xương) | đúng như trên |
| B_LBS | (b) trọng số gốc rig nguồn gộp 54 xương (= `lbs_antonia`, = "Python LBS thuần"), LBS. Nguồn ≤ 6 xương/đỉnh nên k = 6 không cắt | đúng cho phần trọng số; KHÔNG có các phần dưới |
| B_DQS | B_LBS nhưng DQS toàn phần | thông tin |
| B_GOC | (b) rig gốc dựng lại: thêm 6 xương biến dạng GỐC của rig CharMorph mà bản gộp đã chia 0,5/0,5 — `knee.{L,R}` (Copy Rotation shin 0,5, quay quanh đầu knee) và `DEF-thigh-lateral/medial.{L,R}` (đầu gắn chậu, Stretch To một điểm trên đùi, giữ thể tích) — ràng buộc đọc từ `metarig.blend` bằng Blender; + trộn LBS/DQS theo đỉnh như CharMorph (`lib/rigging.py`: modifier thứ hai preserve volume, nhóm `preserve_volume_inv`; phần DQS = 1 − w) | **XẤP XỈ**: không dựng B-bone (Rigify DEF chi có đoạn cong, thigh-lateral 8 đoạn), không corrective smooth (tuỳ chọn lúc finalize), không gian ràng buộc chính xác (lấy nửa góc ở hệ thế giới). Dòng này KHÔNG đủ tin để coi là "rig gốc thật"; xem nhận xét |
| B_GOC_LBS | B_GOC nhưng LBS thuần | thông tin (tách tác dụng xương trợ) |
| C_A18 | (c) A18T (`models/A18T/A18T.blend`, người lớn, rig Rigify 711 xương, 160 DEF): lưới thân `Nguoi_tran.003` (23 145 đỉnh, Basis), trọng số DEF gộp 54 xương bằng ĐÚNG luật newcharmorph, khung dựng bằng `bo_xuong._tu_ncm_khung`, xoay 180° về quy ước nguồn, tư thế nghỉ = nghỉ của A18 (tay hạ ~73°). Modifier A18: 1 Armature, preserve volume TẮT → LBS đúng cách biến dạng gốc | gần đúng: bỏ B-bone của DEF chi; gộp `DEF-upper_arm.001`… về xương chính như Antonia. Lệch T/P ra 0,000 (chưa kiểm vì sao: lưới đối xứng tuyệt đối hoặc không ghép được cặp) |
| C_A18_DQS | A18 + DQS | thông tin; vai 150° V 1,71 là bất thường (DQS xoay 133° từ tư thế nghỉ tay hạ) — đừng dùng |

## Kết quả gọn

| mã | P /67 | nắm tay /30 | ô trượt ngoài nắm tay |
|---|---|---|---|
| APP | **32** | 2 | hang_90 ×2, ngoi_xom đùi ×2, vai_150 ×2, co_ngua_40/neck |
| APP_E | **48** | 18 | như APP |
| A14 | 26 | 2 | APP + khuỷu 120/140 ×4, vai_90 ×2 |
| AV1 | 16 | 2 | A14 + khuỷu 45–90, gối 120, ngồi xổm cẳng chân |
| B_LBS | 18 | 2 | khuỷu 70–140, gối 120, hang_90, vai_90, vai_150, cổ ngửa, ngồi xổm 4 ô |
| B_DQS | 13 | 2 | như B_LBS + cổ cúi/xoay/nghiêng (bẹp, lật), trừ cổ ngửa |
| B_GOC | 11 | 2 | như B_DQS + ngồi xổm bàn chân |
| B_GOC_LBS | 16 | 2 | như B_LBS + ngồi xổm bàn chân |
| C_A18 | 11 | 1 | mọi khuỷu, gối, háng, vai 90/150, đầu cúi/ngửa, cổ nghiêng, ngồi xổm 4 ô, vặn thân |
| C_A18_DQS | 13 | 0 | tương tự |

Không mốc nào vượt app. Mốc tốt nhất (A14 = 26) vẫn dưới app mặc định (32).

## Tư thế nghỉ

Mọi mốc, mọi 67 ô ở tư thế nghỉ (ma trận da = I): 0 ô trượt, |V−1| = 0, Σ đếm = 0, lồi/lõm 0 mm. Đúng theo định nghĩa
(mọi chỉ số đo TƯƠNG ĐỐI so với lưới nghỉ), nên không có ngưỡng nào "vô lý ngay từ nghỉ"; phép thử này không phân biệt được
gì thêm.

## Bảng 18 ô × chỉ số bị ngưỡng chặn (rút gọn; bảng đủ 10 dòng ở phần máy in bên dưới)

Giá trị: tốt nhất trong (L, R). "Mốc tốt nhất" = tốt nhất trong A14, AV1, B_LBS, B_DQS, B_GOC, B_GOC_LBS, C_A18 (bỏ C_A18_DQS ở vai vì hỏng).
✗ = không mốc nào đạt.

| ô | chỉ số | ngưỡng | app tốt nhất (APP_E) | APP | A14 | B_LBS | B_GOC | C_A18 | mốc tốt nhất |
|---|---|---|---|---|---|---|---|---|---|
| hang_90 đùi | lat | ≤ 20 | 47 / 49 | 47 / 49 | 47 | 123 | 147 | 68 | 46 (A18 DQS) ✗ |
| hang_90 đùi | xuyen | ≤ 30 | 91 / 83 | 91 / 83 | 89 / 80 | 130 | 163 | 99 | 80 ✗ |
| hang_90 đùi | bep05 | ≤ 60 | 97 / 102 | 97 / 102 | 96 | 179 | 137 | 86 | 65 (A18 DQS) ✗ |
| ngoi_xom đùi | lat | ≤ 20 | 105 / 108 | 105 / 108 | 103 | 186 | 264 | 98 | 87 (A18 DQS) ✗ |
| ngoi_xom đùi | xuyen | ≤ 30 | 227 / 231 | 227 / 231 | 233 | 156 | 259 | 135 | 127 ✗ |
| ngoi_xom đùi | bep05 | ≤ 60 | 129 / 134 | 129 / 134 | 130 | 224 | 58 ✓ | 52 ✓ | 48 — mốc ĐẠT, app không |
| vai_150 cánh tay | V | ≥ 0,95 | 0,970 / 1,001 ✓ | ✓ | 0,963 / 0,937 | 0,786 | 0,910 | 0,945 / 0,929 | app đạt, mốc phần lớn trượt |
| vai_150 cánh tay | bep05 | ≤ 37 | 66 / 55 | 66 / 55 | 66 / 63 | 124 | 105 | 41 / 40 | 40 ✗ (A18 sát) |
| vai_150 cánh tay | canh_max | ≤ 3,0 | 4,19 / 2,61 ✓R | 4,19 / 2,61 | 4,18 / 2,53 | 6,02 | 7,21 | 3,53 / 3,52 | L: 3,53 ✗ ; R: app đạt |
| vai_150 cánh tay | canh_min | ≥ 0,43 | 0,297 / 0,307 | như | 0,299 / 0,334 | 0,123 | 0,253 | 0,302 / 0,304 | 0,334 ✗ |
| nắm tay gốc 4 ngón (.01) | lat | ≤ 0 | 6–10 | 59–76 | 59–76 | 59–76 | 17–22 | 97–106 | 17 ✗ |
| nắm tay Index.01 | lồi | ≤ 2 mm | 12,7 | 13,3 | 13,3 | 13,3 | 14,7 | **0,75** ✓ | A18 ĐẠT, app không |
| nắm tay Ring.01 | lồi | ≤ 2 mm | 3,19 | 3,23 | 3,23 | 3,23 | 3,37 | **0,71–1,56** ✓ | A18 ĐẠT, app không |
| nắm tay Ring.01 | V | ≥ 0,93 | 0,888 / 0,872 | 0,707 | 0,707 | 0,707 | 0,859 | 0,829 / 0,840 | 0,939 / 0,951 (A18 DQS) — mốc đạt V (ô vẫn trượt lật) |
| nắm tay Middle/Little.01 | V | ≥ 0,93 | 0,83–0,88 | 0,77–0,82 | như APP | như APP | 0,93–0,96 ✓ | 0,74–1,00 | B_DQS/B_GOC đạt V (nhưng lật 17–22) |
| nắm tay thumb.01 | V/lật | V ≥ 0,93, lật 0 | V 0,900, lật 0/1 | đạt | đạt | đạt | đạt | lật 1 | A14/B đạt (A18 lật 1); app_E trượt V 0,900 (do ngón GOC_GON) |
| nắm tay thumb.02 | V | ≤ 1,05 | 1,49 | 1,20 | 1,20 | 1,20 | 1,19 | 0,81 (trượt dưới) | ✗ (mọi mốc trượt, hai phía) |
| nắm tay thumb.02 | lồi | ≤ 2 mm | 8,41 | 7,32 | 7,32 | 7,32 | 7,24 | 3,64 | ✗ |

## Nhận xét thẳng

1. **Không mốc nào đạt** (cả 7 mốc, kể cả rig gốc dựng lại và A18 người lớn) ở các ngưỡng sau → nghi NGƯỠNG/TƯ THẾ quá
   chặt so với da biến dạng theo xương (LBS/DQS ± xương trợ), không phải lỗi riêng của app:
   - háng 90° đùi: lật ≤ 20 (mốc tốt nhất 46), xuyên ≤ 30 (80), bẹp ≤ 60 (65);
   - ngồi xổm đùi: lật ≤ 20 (87), xuyên ≤ 30 (127);
   - vai 150°: bẹp ≤ 37 (40, A18 sát), cạnh min ≥ 0,43 (0,334), cạnh max ≤ 3,0 bên trái (3,53);
   - nắm tay gốc 4 ngón: lật = 0 (tốt nhất 17; A18 ~100);
   - nắm tay thumb.02: V ≤ 1,05 và lồi ≤ 2 mm (tốt nhất 7,2 mm trên Antonia, 3,6 mm A18).
   Ở 18 ô app đang trượt: KHÔNG ô nào có mốc đạt trọn ô. 39/67 ô không mốc nào đạt (gồm cả 18 ô này).
2. **Mốc đạt mà app không** (→ lỗi app, không phải ngưỡng):
   - ngồi xổm đùi bẹp ≤ 60: B_GOC 58/59, A18 52/53 (app 129/134) — xương trợ chậu–đùi gốc / trọng số A18 giảm bẹp;
   - nắm tay lồi Index.01, Ring.01 ≤ 2 mm: A18 0,7–1,6 mm (app 3,2–13,3 mm) — da/khớp ngón Antonia + thước lồi ngón;
   - nắm tay V Middle/Little.01 ≥ 0,93: B_DQS/B_GOC đạt (app LBS 0,77–0,88) — DQS giữ thể tích đốt ngón;
   - co_ngua_40/neck V ≥ 0,97: B_DQS, B_GOC, A18 đạt (app 0,960) — ô duy nhất ngoài 18 ô; app LBS cổ hụt 1 %;
   - thumb.01 V (chỉ APP_E trượt 0,900 do ngón GOC_GON; APP và mọi mốc đạt).
3. **App đạt mà mọi mốc trượt** (xương phụ của app thật sự hơn rig gốc): khuỷu 120/140 V, vai 90 V, vai 150 V, gối 120,
   khuỷu 45–90 (A18, B_*). Ngưỡng ở các ô này hợp lý vì app đã chứng minh đạt được.
4. B_GOC (dựng thêm xương trợ gốc + trộn DQS) KHÔNG tốt hơn B_LBS/B_DQS (11 so với 13/18): knee nửa góc quay quanh đầu
   knee cao hơn khớp ~9 cm làm gối 120° tệ đi (V 0,794 → 0,705 ở LBS). Có thể do thiếu B-bone/gian ràng buộc đúng — tôi
   không kiểm được với Blender thật trong thời gian này, nên coi B_LBS/B_DQS là mốc (b) tin được; B_GOC chỉ là thông tin.
5. Toàn cục: lệch T/P ≤ 0,05 mm trượt ở mọi dòng Antonia (2,6–4,4 mm, do lưới nguồn lệch); A18 ra 0,000 (chưa kiểm cách
   ghép cặp). |V thân − 1| ≤ 2 % trượt ở B_LBS (7,6 %), B_GOC (3,0 %), A18 (5,1 %); app 1,05 % đạt.

Kết luận cho người dùng: trong 18 ô app đang trượt, các ngưỡng **lật/xuyên ở háng 90°–ngồi xổm, bẹp/cạnh ở vai 150°,
lật = 0 ở gốc ngón khi nắm tay, V/lồi ở thumb.02** không bộ da tham chiếu nào đạt — đáng xem lại ngưỡng (hoặc tư thế).
Riêng **bẹp đùi ngồi xổm** và **lồi gốc ngón trỏ/áp út khi nắm tay** có mốc đạt → còn là việc của app.

## Giới hạn

- (a) không có DQS hay xương phụ kiểu khác trong Python (`bo_xuong` không có DQS) → chỉ hai dòng A14, AV1.
- (b) chỉ nguồn mặc định `antonia_e.npz` + file rig mà nó dựng từ (`characters/Antonia/{weights,joints}/rigify.npz`,
  `metarig.blend` chỉ đọc ràng buộc). Không MB-Lab, không file Epic. Không dựng B-bone, corrective smooth.
- (c) A18T: dùng `models/A18T/A18T.blend` (bản chốt A18 + tóc; thân trùng A18 theo `PHIEN_BAN_A.md`), không đọc nhị
  phân bằng Read, chỉ mở bằng Blender nền để xuất; không dùng model nào khác.
- Cột "app tốt nhất" = APP_E (LBS + GOC_GON, không hình sửa), không phải F có hình sửa (49/67).

---

# Phần máy in (nguyên văn từ test, lần chạy 2026-12-12)

## Kết quả từng dòng (cổng P, cùng lần chạy)

### [APP] app mặc định (#14+#18+#16, LBS, k=6) — đối chứng

P 32/67 · nắm tay 2/30 · lệch T/P 2.609 mm · |V thân−1| 0.01047 · toàn cục trượt ["lech_trai_phai_mm"]

- hang_90/leftUpperLeg: lat 47 (≤ 20), xuyen 91 (≤ 30), bep05 97 (≤ 60)
- hang_90/rightUpperLeg: lat 49 (≤ 20), xuyen 83 (≤ 30), bep05 102 (≤ 60)
- vai_150/leftUpperArm: bep05 66 (≤ 37), canh_max 4.193 (≤ 3.000), canh_min 0.297 (≥ 0.430)
- vai_150/rightUpperArm: bep05 55 (≤ 37), canh_min 0.307 (≥ 0.430)
- co_ngua_40/neck: v_min 0.960 (≥ 0.970)
- ngoi_xom/leftUpperLeg: lat 105 (≤ 20), xuyen 227 (≤ 30), bep05 129 (≤ 60)
- ngoi_xom/rightUpperLeg: lat 108 (≤ 20), xuyen 231 (≤ 30), bep05 134 (≤ 60)
- nam_tay/leftIndexProximal: lat 70 (≤ 0), loi 13.339 (≤ 2.000)
- nam_tay/leftIndexIntermediate: v_min 0.489 (≥ 0.930), lat 10 (≤ 0)
- nam_tay/leftIndexDistal: v_min 0.748 (≥ 0.930)
- nam_tay/leftMiddleProximal: v_min 0.812 (≥ 0.930), lat 70 (≤ 0)
- nam_tay/leftMiddleIntermediate: v_min 0.554 (≥ 0.930), lat 22 (≤ 0)
- nam_tay/leftMiddleDistal: v_min 0.748 (≥ 0.930)
- nam_tay/leftRingProximal: v_min 0.707 (≥ 0.930), lat 70 (≤ 0), loi 3.226 (≤ 2.000)
- nam_tay/leftRingIntermediate: v_min 0.605 (≥ 0.930), lat 16 (≤ 0)
- nam_tay/leftRingDistal: v_min 0.758 (≥ 0.930)
- nam_tay/leftLittleProximal: v_min 0.766 (≥ 0.930), lat 59 (≤ 0)
- nam_tay/leftLittleIntermediate: v_min 0.650 (≥ 0.930), lat 14 (≤ 0)
- nam_tay/leftLittleDistal: v_min 0.739 (≥ 0.930)
- nam_tay/leftThumbProximal: v_max 1.200 (≤ 1.050), loi 7.320 (≤ 2.000)
- nam_tay/leftThumbDistal: v_min 0.822 (≥ 0.930)
- nam_tay/rightIndexProximal: lat 76 (≤ 0), loi 13.339 (≤ 2.000)
- nam_tay/rightIndexIntermediate: v_min 0.488 (≥ 0.930), lat 15 (≤ 0)
- nam_tay/rightIndexDistal: v_min 0.748 (≥ 0.930)
- nam_tay/rightMiddleProximal: v_min 0.818 (≥ 0.930), lat 76 (≤ 0)
- nam_tay/rightMiddleIntermediate: v_min 0.554 (≥ 0.930), lat 22 (≤ 0)
- nam_tay/rightMiddleDistal: v_min 0.750 (≥ 0.930)
- nam_tay/rightRingProximal: v_min 0.707 (≥ 0.930), lat 76 (≤ 0), loi 3.226 (≤ 2.000)
- nam_tay/rightRingIntermediate: v_min 0.607 (≥ 0.930), lat 15 (≤ 0)
- nam_tay/rightRingDistal: v_min 0.758 (≥ 0.930)
- nam_tay/rightLittleProximal: v_min 0.769 (≥ 0.930), lat 60 (≤ 0)
- nam_tay/rightLittleIntermediate: v_min 0.646 (≥ 0.930), lat 15 (≤ 0)
- nam_tay/rightLittleDistal: v_min 0.739 (≥ 0.930)
- nam_tay/rightThumbProximal: v_max 1.199 (≤ 1.050), loi 7.320 (≤ 2.000)
- nam_tay/rightThumbDistal: v_min 0.822 (≥ 0.930)

### [APP_E] app + ngón GOC_GON (LBS; app tốt nhất KHÔNG hình sửa)

P 48/67 · nắm tay 18/30 · lệch T/P 2.609 mm · |V thân−1| 0.01047 · toàn cục trượt ["lech_trai_phai_mm"]

- hang_90/leftUpperLeg: lat 47 (≤ 20), xuyen 91 (≤ 30), bep05 97 (≤ 60)
- hang_90/rightUpperLeg: lat 49 (≤ 20), xuyen 83 (≤ 30), bep05 102 (≤ 60)
- vai_150/leftUpperArm: bep05 66 (≤ 37), canh_max 4.193 (≤ 3.000), canh_min 0.297 (≥ 0.430)
- vai_150/rightUpperArm: bep05 55 (≤ 37), canh_min 0.307 (≥ 0.430)
- co_ngua_40/neck: v_min 0.960 (≥ 0.970)
- ngoi_xom/leftUpperLeg: lat 105 (≤ 20), xuyen 227 (≤ 30), bep05 129 (≤ 60)
- ngoi_xom/rightUpperLeg: lat 108 (≤ 20), xuyen 231 (≤ 30), bep05 134 (≤ 60)
- nam_tay/leftIndexProximal: lat 6 (≤ 0), loi 12.687 (≤ 2.000)
- nam_tay/leftMiddleProximal: v_min 0.834 (≥ 0.930), lat 6 (≤ 0)
- nam_tay/leftRingProximal: v_min 0.888 (≥ 0.930), lat 6 (≤ 0), loi 3.188 (≤ 2.000)
- nam_tay/leftLittleProximal: v_min 0.880 (≥ 0.930), lat 6 (≤ 0), loi 2.916 (≤ 2.000)
- nam_tay/leftThumbMetacarpal: v_min 0.900 (≥ 0.930)
- nam_tay/leftThumbProximal: v_max 1.490 (≤ 1.050), loi 8.415 (≤ 2.000)
- nam_tay/rightIndexProximal: lat 10 (≤ 0), loi 12.690 (≤ 2.000)
- nam_tay/rightMiddleProximal: v_min 0.832 (≥ 0.930), lat 10 (≤ 0)
- nam_tay/rightRingProximal: v_min 0.872 (≥ 0.930), lat 10 (≤ 0), loi 3.188 (≤ 2.000)
- nam_tay/rightLittleProximal: v_min 0.863 (≥ 0.930), lat 10 (≤ 0), loi 2.916 (≤ 2.000)
- nam_tay/rightThumbMetacarpal: v_min 0.900 (≥ 0.930), lat 1 (≤ 0)
- nam_tay/rightThumbProximal: v_max 1.491 (≤ 1.050), loi 8.412 (≤ 2.000)

### [A14] (a) da Python #14 (phu14_antonia_f32) trên cây #14

P 26/67 · nắm tay 2/30 · lệch T/P 3.187 mm · |V thân−1| 0.00910 · toàn cục trượt ["lech_trai_phai_mm"]

- khuyu_120/leftLowerArm: v_min 0.916 (≥ 0.950)
- khuyu_120/rightLowerArm: v_min 0.915 (≥ 0.950)
- khuyu_140/leftLowerArm: v_min 0.864 (≥ 0.950)
- khuyu_140/rightLowerArm: v_min 0.863 (≥ 0.950)
- hang_90/leftUpperLeg: lat 47 (≤ 20), xuyen 89 (≤ 30), bep05 96 (≤ 60)
- hang_90/rightUpperLeg: lat 49 (≤ 20), xuyen 80 (≤ 30), bep05 100 (≤ 60)
- vai_90/leftUpperArm: v_min 0.968 (≥ 0.970)
- vai_90/rightUpperArm: v_min 0.935 (≥ 0.970)
- vai_150/leftUpperArm: bep05 66 (≤ 37), canh_max 4.176 (≤ 3.000), canh_min 0.299 (≥ 0.430)
- vai_150/rightUpperArm: v_min 0.937 (≥ 0.950), bep05 63 (≤ 37), canh_min 0.334 (≥ 0.430)
- co_ngua_40/neck: v_min 0.960 (≥ 0.970)
- ngoi_xom/leftUpperLeg: lat 103 (≤ 20), xuyen 233 (≤ 30), bep05 130 (≤ 60)
- ngoi_xom/rightUpperLeg: lat 107 (≤ 20), xuyen 237 (≤ 30), bep05 134 (≤ 60)
- nam_tay/leftIndexProximal: lat 70 (≤ 0), loi 13.339 (≤ 2.000)
- nam_tay/leftIndexIntermediate: v_min 0.489 (≥ 0.930), lat 10 (≤ 0)
- nam_tay/leftIndexDistal: v_min 0.748 (≥ 0.930)
- nam_tay/leftMiddleProximal: v_min 0.812 (≥ 0.930), lat 70 (≤ 0)
- nam_tay/leftMiddleIntermediate: v_min 0.554 (≥ 0.930), lat 22 (≤ 0)
- nam_tay/leftMiddleDistal: v_min 0.748 (≥ 0.930)
- nam_tay/leftRingProximal: v_min 0.707 (≥ 0.930), lat 70 (≤ 0), loi 3.226 (≤ 2.000)
- nam_tay/leftRingIntermediate: v_min 0.605 (≥ 0.930), lat 16 (≤ 0)
- nam_tay/leftRingDistal: v_min 0.758 (≥ 0.930)
- nam_tay/leftLittleProximal: v_min 0.766 (≥ 0.930), lat 59 (≤ 0)
- nam_tay/leftLittleIntermediate: v_min 0.650 (≥ 0.930), lat 14 (≤ 0)
- nam_tay/leftLittleDistal: v_min 0.739 (≥ 0.930)
- nam_tay/leftThumbProximal: v_max 1.200 (≤ 1.050), loi 7.320 (≤ 2.000)
- nam_tay/leftThumbDistal: v_min 0.822 (≥ 0.930)
- nam_tay/rightIndexProximal: lat 76 (≤ 0), loi 13.339 (≤ 2.000)
- nam_tay/rightIndexIntermediate: v_min 0.488 (≥ 0.930), lat 15 (≤ 0)
- nam_tay/rightIndexDistal: v_min 0.748 (≥ 0.930)
- nam_tay/rightMiddleProximal: v_min 0.818 (≥ 0.930), lat 76 (≤ 0)
- nam_tay/rightMiddleIntermediate: v_min 0.554 (≥ 0.930), lat 22 (≤ 0)
- nam_tay/rightMiddleDistal: v_min 0.750 (≥ 0.930)
- nam_tay/rightRingProximal: v_min 0.707 (≥ 0.930), lat 76 (≤ 0), loi 3.226 (≤ 2.000)
- nam_tay/rightRingIntermediate: v_min 0.607 (≥ 0.930), lat 15 (≤ 0)
- nam_tay/rightRingDistal: v_min 0.758 (≥ 0.930)
- nam_tay/rightLittleProximal: v_min 0.769 (≥ 0.930), lat 60 (≤ 0)
- nam_tay/rightLittleIntermediate: v_min 0.646 (≥ 0.930), lat 15 (≤ 0)
- nam_tay/rightLittleDistal: v_min 0.739 (≥ 0.930)
- nam_tay/rightThumbProximal: v_max 1.199 (≤ 1.050), loi 7.320 (≤ 2.000)
- nam_tay/rightThumbDistal: v_min 0.822 (≥ 0.930)

### [AV1] (a) da Python vòng 1 (phu_antonia, 174 xương)

P 16/67 · nắm tay 2/30 · lệch T/P 4.439 mm · |V thân−1| 0.01088 · toàn cục trượt ["lech_trai_phai_mm"]

- khuyu_45/leftLowerArm: loi 1.068 (≤ 1.000)
- khuyu_45/rightLowerArm: loi 1.070 (≤ 1.000)
- khuyu_70/leftLowerArm: loi 3.366 (≤ 2.000)
- khuyu_70/rightLowerArm: loi 3.369 (≤ 2.000)
- khuyu_90/leftLowerArm: loi 4.925 (≤ 4.000)
- khuyu_90/rightLowerArm: loi 4.926 (≤ 4.000)
- khuyu_120/leftLowerArm: v_min 0.928 (≥ 0.950)
- khuyu_120/rightLowerArm: v_min 0.927 (≥ 0.950)
- khuyu_140/leftLowerArm: v_min 0.885 (≥ 0.950), xuyen 27 (≤ 20)
- khuyu_140/rightLowerArm: v_min 0.884 (≥ 0.950), xuyen 26 (≤ 20)
- goi_120/leftLowerLeg: gian2 35 (≤ 15), bep05 79 (≤ 40)
- goi_120/rightLowerLeg: gian2 36 (≤ 15), bep05 80 (≤ 40)
- hang_90/leftUpperLeg: lat 47 (≤ 20), xuyen 89 (≤ 30), bep05 96 (≤ 60)
- hang_90/rightUpperLeg: lat 49 (≤ 20), xuyen 80 (≤ 30), bep05 100 (≤ 60)
- vai_90/leftUpperArm: v_min 0.968 (≥ 0.970)
- vai_90/rightUpperArm: v_min 0.935 (≥ 0.970)
- vai_150/leftUpperArm: bep05 67 (≤ 37), canh_max 4.233 (≤ 3.000), canh_min 0.292 (≥ 0.430)
- vai_150/rightUpperArm: v_min 0.937 (≥ 0.950), bep05 63 (≤ 37), canh_min 0.334 (≥ 0.430)
- co_ngua_40/neck: v_min 0.960 (≥ 0.970)
- ngoi_xom/leftUpperLeg: lat 103 (≤ 20), xuyen 233 (≤ 30), bep05 130 (≤ 60)
- ngoi_xom/rightUpperLeg: lat 107 (≤ 20), xuyen 237 (≤ 30), bep05 134 (≤ 60)
- ngoi_xom/leftLowerLeg: v_min 0.939 (≥ 0.950), xuyen 62 (≤ 30), bep05 113 (≤ 60)
- ngoi_xom/rightLowerLeg: v_min 0.937 (≥ 0.950), xuyen 56 (≤ 30), bep05 115 (≤ 60)
- nam_tay/leftIndexProximal: lat 70 (≤ 0), loi 13.339 (≤ 2.000)
- nam_tay/leftIndexIntermediate: v_min 0.489 (≥ 0.930), lat 10 (≤ 0)
- nam_tay/leftIndexDistal: v_min 0.748 (≥ 0.930)
- nam_tay/leftMiddleProximal: v_min 0.812 (≥ 0.930), lat 70 (≤ 0)
- nam_tay/leftMiddleIntermediate: v_min 0.554 (≥ 0.930), lat 22 (≤ 0)
- nam_tay/leftMiddleDistal: v_min 0.748 (≥ 0.930)
- nam_tay/leftRingProximal: v_min 0.707 (≥ 0.930), lat 70 (≤ 0), loi 3.226 (≤ 2.000)
- nam_tay/leftRingIntermediate: v_min 0.605 (≥ 0.930), lat 16 (≤ 0)
- nam_tay/leftRingDistal: v_min 0.758 (≥ 0.930)
- nam_tay/leftLittleProximal: v_min 0.766 (≥ 0.930), lat 59 (≤ 0)
- nam_tay/leftLittleIntermediate: v_min 0.650 (≥ 0.930), lat 14 (≤ 0)
- nam_tay/leftLittleDistal: v_min 0.739 (≥ 0.930)
- nam_tay/leftThumbProximal: v_max 1.200 (≤ 1.050), loi 7.320 (≤ 2.000)
- nam_tay/leftThumbDistal: v_min 0.822 (≥ 0.930)
- nam_tay/rightIndexProximal: lat 76 (≤ 0), loi 13.339 (≤ 2.000)
- nam_tay/rightIndexIntermediate: v_min 0.488 (≥ 0.930), lat 15 (≤ 0)
- nam_tay/rightIndexDistal: v_min 0.748 (≥ 0.930)
- nam_tay/rightMiddleProximal: v_min 0.818 (≥ 0.930), lat 76 (≤ 0)
- nam_tay/rightMiddleIntermediate: v_min 0.554 (≥ 0.930), lat 22 (≤ 0)
- nam_tay/rightMiddleDistal: v_min 0.750 (≥ 0.930)
- nam_tay/rightRingProximal: v_min 0.707 (≥ 0.930), lat 76 (≤ 0), loi 3.226 (≤ 2.000)
- nam_tay/rightRingIntermediate: v_min 0.607 (≥ 0.930), lat 15 (≤ 0)
- nam_tay/rightRingDistal: v_min 0.758 (≥ 0.930)
- nam_tay/rightLittleProximal: v_min 0.769 (≥ 0.930), lat 60 (≤ 0)
- nam_tay/rightLittleIntermediate: v_min 0.646 (≥ 0.930), lat 15 (≤ 0)
- nam_tay/rightLittleDistal: v_min 0.739 (≥ 0.930)
- nam_tay/rightThumbProximal: v_max 1.199 (≤ 1.050), loi 7.320 (≤ 2.000)
- nam_tay/rightThumbDistal: v_min 0.822 (≥ 0.930)

### [B_LBS] (b) da gốc rig nguồn gộp 54 xương, LBS (= Python LBS thuần)

P 18/67 · nắm tay 2/30 · lệch T/P 2.609 mm · |V thân−1| 0.07611 · toàn cục trượt ["lech_trai_phai_mm", "the_tich_than"]

- khuyu_70/leftLowerArm: v_min 0.956 (≥ 0.970)
- khuyu_70/rightLowerArm: v_min 0.955 (≥ 0.970), nep 2 (≤ 1)
- khuyu_90/leftLowerArm: v_min 0.926 (≥ 0.950), lat 15 (≤ 0), xuyen 24 (≤ 5), nep 16 (≤ 5), lom -5.029 (≥ -3.000)
- khuyu_90/rightLowerArm: v_min 0.926 (≥ 0.950), lat 16 (≤ 0), xuyen 26 (≤ 5), nep 15 (≤ 5), lom -5.030 (≥ -3.000)
- khuyu_120/leftLowerArm: v_min 0.884 (≥ 0.950), lat 45 (≤ 5), xuyen 73 (≤ 10), nep 18 (≤ 10)
- khuyu_120/rightLowerArm: v_min 0.884 (≥ 0.950), lat 45 (≤ 5), xuyen 73 (≤ 10), nep 20 (≤ 10)
- khuyu_140/leftLowerArm: v_min 0.863 (≥ 0.950), r_min 0.843 (≥ 0.950), lat 48 (≤ 10), xuyen 97 (≤ 20)
- khuyu_140/rightLowerArm: v_min 0.863 (≥ 0.950), r_min 0.843 (≥ 0.950), lat 52 (≤ 10), xuyen 100 (≤ 20)
- goi_120/leftLowerLeg: v_min 0.794 (≥ 0.950), lat 37 (≤ 5), bep05 156 (≤ 40)
- goi_120/rightLowerLeg: v_min 0.795 (≥ 0.950), lat 37 (≤ 5), bep05 150 (≤ 40)
- hang_90/leftUpperLeg: v_min 0.810 (≥ 0.950), lat 123 (≤ 20), xuyen 130 (≤ 30), bep05 179 (≤ 60)
- hang_90/rightUpperLeg: v_min 0.809 (≥ 0.950), lat 127 (≤ 20), xuyen 134 (≤ 30), bep05 181 (≤ 60)
- vai_90/leftUpperArm: v_min 0.862 (≥ 0.970), gian2 15 (≤ 10)
- vai_90/rightUpperArm: v_min 0.837 (≥ 0.970)
- vai_150/leftUpperArm: v_min 0.786 (≥ 0.950), bep05 124 (≤ 37), canh_max 6.016 (≤ 3.000), canh_min 0.123 (≥ 0.430)
- vai_150/rightUpperArm: v_min 0.741 (≥ 0.950), bep05 117 (≤ 37), canh_max 4.539 (≤ 3.000), canh_min 0.123 (≥ 0.430)
- co_ngua_40/neck: v_min 0.961 (≥ 0.970)
- ngoi_xom/leftUpperLeg: v_min 0.679 (≥ 0.950), lat 189 (≤ 20), xuyen 156 (≤ 30), bep05 226 (≤ 60)
- ngoi_xom/rightUpperLeg: v_min 0.678 (≥ 0.950), lat 186 (≤ 20), xuyen 160 (≤ 30), bep05 224 (≤ 60)
- ngoi_xom/leftLowerLeg: v_min 0.770 (≥ 0.950), lat 64 (≤ 20), xuyen 56 (≤ 30), bep05 182 (≤ 60)
- ngoi_xom/rightLowerLeg: v_min 0.771 (≥ 0.950), lat 65 (≤ 20), xuyen 62 (≤ 30), bep05 181 (≤ 60)
- nam_tay/leftIndexProximal: lat 70 (≤ 0), loi 13.339 (≤ 2.000)
- nam_tay/leftIndexIntermediate: v_min 0.489 (≥ 0.930), lat 10 (≤ 0)
- nam_tay/leftIndexDistal: v_min 0.748 (≥ 0.930)
- nam_tay/leftMiddleProximal: v_min 0.812 (≥ 0.930), lat 70 (≤ 0)
- nam_tay/leftMiddleIntermediate: v_min 0.554 (≥ 0.930), lat 22 (≤ 0)
- nam_tay/leftMiddleDistal: v_min 0.748 (≥ 0.930)
- nam_tay/leftRingProximal: v_min 0.707 (≥ 0.930), lat 70 (≤ 0), loi 3.226 (≤ 2.000)
- nam_tay/leftRingIntermediate: v_min 0.605 (≥ 0.930), lat 16 (≤ 0)
- nam_tay/leftRingDistal: v_min 0.758 (≥ 0.930)
- nam_tay/leftLittleProximal: v_min 0.766 (≥ 0.930), lat 59 (≤ 0)
- nam_tay/leftLittleIntermediate: v_min 0.650 (≥ 0.930), lat 14 (≤ 0)
- nam_tay/leftLittleDistal: v_min 0.739 (≥ 0.930)
- nam_tay/leftThumbProximal: v_max 1.200 (≤ 1.050), loi 7.320 (≤ 2.000)
- nam_tay/leftThumbDistal: v_min 0.822 (≥ 0.930)
- nam_tay/rightIndexProximal: lat 76 (≤ 0), loi 13.339 (≤ 2.000)
- nam_tay/rightIndexIntermediate: v_min 0.488 (≥ 0.930), lat 15 (≤ 0)
- nam_tay/rightIndexDistal: v_min 0.748 (≥ 0.930)
- nam_tay/rightMiddleProximal: v_min 0.818 (≥ 0.930), lat 76 (≤ 0)
- nam_tay/rightMiddleIntermediate: v_min 0.554 (≥ 0.930), lat 22 (≤ 0)
- nam_tay/rightMiddleDistal: v_min 0.750 (≥ 0.930)
- nam_tay/rightRingProximal: v_min 0.707 (≥ 0.930), lat 76 (≤ 0), loi 3.226 (≤ 2.000)
- nam_tay/rightRingIntermediate: v_min 0.607 (≥ 0.930), lat 15 (≤ 0)
- nam_tay/rightRingDistal: v_min 0.758 (≥ 0.930)
- nam_tay/rightLittleProximal: v_min 0.769 (≥ 0.930), lat 60 (≤ 0)
- nam_tay/rightLittleIntermediate: v_min 0.646 (≥ 0.930), lat 15 (≤ 0)
- nam_tay/rightLittleDistal: v_min 0.739 (≥ 0.930)
- nam_tay/rightThumbProximal: v_max 1.199 (≤ 1.050), loi 7.320 (≤ 2.000)
- nam_tay/rightThumbDistal: v_min 0.822 (≥ 0.930)

### [B_DQS] (b) da gốc gộp 54 xương, DQS

P 13/67 · nắm tay 2/30 · lệch T/P 2.611 mm · |V thân−1| 0.01896 · toàn cục trượt ["lech_trai_phai_mm"]

- khuyu_70/leftLowerArm: v_min 0.966 (≥ 0.970)
- khuyu_70/rightLowerArm: v_min 0.965 (≥ 0.970)
- khuyu_90/leftLowerArm: v_min 0.946 (≥ 0.950), lat 15 (≤ 0), xuyen 16 (≤ 5), nep 13 (≤ 5)
- khuyu_90/rightLowerArm: v_min 0.946 (≥ 0.950), lat 15 (≤ 0), xuyen 18 (≤ 5), nep 10 (≤ 5)
- khuyu_120/leftLowerArm: v_min 0.917 (≥ 0.950), lat 49 (≤ 5), xuyen 82 (≤ 10), nep 21 (≤ 10)
- khuyu_120/rightLowerArm: v_min 0.917 (≥ 0.950), lat 51 (≤ 5), xuyen 85 (≤ 10), nep 23 (≤ 10)
- khuyu_140/leftLowerArm: v_min 0.898 (≥ 0.950), lat 63 (≤ 10), xuyen 86 (≤ 20)
- khuyu_140/rightLowerArm: v_min 0.898 (≥ 0.950), lat 62 (≤ 10), xuyen 89 (≤ 20)
- goi_120/leftLowerLeg: v_min 0.918 (≥ 0.950), lat 13 (≤ 5), gian2 41 (≤ 15), bep05 98 (≤ 40)
- goi_120/rightLowerLeg: v_min 0.916 (≥ 0.950), lat 14 (≤ 5), gian2 39 (≤ 15), bep05 95 (≤ 40)
- hang_90/leftUpperLeg: v_max 1.085 (≤ 1.050), lat 75 (≤ 20), xuyen 135 (≤ 30), bep05 112 (≤ 60)
- hang_90/rightUpperLeg: v_max 1.084 (≤ 1.050), lat 77 (≤ 20), xuyen 135 (≤ 30), bep05 114 (≤ 60)
- vai_90/leftUpperArm: v_min 0.910 (≥ 0.970), gian2 17 (≤ 10)
- vai_90/rightUpperArm: v_min 0.889 (≥ 0.970)
- vai_150/leftUpperArm: v_min 0.910 (≥ 0.950), bep05 105 (≤ 37), canh_max 7.212 (≤ 3.000), canh_min 0.253 (≥ 0.430)
- vai_150/rightUpperArm: v_min 0.879 (≥ 0.950), bep05 104 (≤ 37), canh_max 5.495 (≤ 3.000), canh_min 0.253 (≥ 0.430)
- co_cui_40/neck: bep05 13 (≤ 12)
- co_cui_40/head: bep05 13 (≤ 12)
- co_xoay_40/neck: bep05 15 (≤ 12)
- co_xoay_40/head: bep05 15 (≤ 12)
- co_nghieng_40/neck: lat 2 (≤ 0)
- co_nghieng_40/head: lat 2 (≤ 0)
- ngoi_xom/leftUpperLeg: v_max 1.113 (≤ 1.050), lat 118 (≤ 20), xuyen 231 (≤ 30), bep05 91 (≤ 60)
- ngoi_xom/rightUpperLeg: v_max 1.113 (≤ 1.050), lat 118 (≤ 20), xuyen 232 (≤ 30), bep05 93 (≤ 60)
- ngoi_xom/leftLowerLeg: v_min 0.906 (≥ 0.950), lat 34 (≤ 20), xuyen 54 (≤ 30), bep05 109 (≤ 60)
- ngoi_xom/rightLowerLeg: v_min 0.905 (≥ 0.950), lat 33 (≤ 20), xuyen 50 (≤ 30), bep05 110 (≤ 60)
- nam_tay/leftIndexProximal: v_max 1.157 (≤ 1.050), lat 17 (≤ 0), loi 14.739 (≤ 2.000)
- nam_tay/leftIndexIntermediate: v_min 0.703 (≥ 0.930)
- nam_tay/leftIndexDistal: v_min 0.821 (≥ 0.930)
- nam_tay/leftMiddleProximal: lat 17 (≤ 0)
- nam_tay/leftMiddleIntermediate: v_min 0.724 (≥ 0.930), lat 5 (≤ 0)
- nam_tay/leftMiddleDistal: v_min 0.825 (≥ 0.930)
- nam_tay/leftRingProximal: v_min 0.859 (≥ 0.930), lat 17 (≤ 0), loi 3.369 (≤ 2.000)
- nam_tay/leftRingIntermediate: v_min 0.822 (≥ 0.930)
- nam_tay/leftRingDistal: v_min 0.836 (≥ 0.930)
- nam_tay/leftLittleProximal: lat 17 (≤ 0)
- nam_tay/leftLittleIntermediate: v_min 0.844 (≥ 0.930), lat 7 (≤ 0)
- nam_tay/leftLittleDistal: v_min 0.838 (≥ 0.930)
- nam_tay/leftThumbProximal: v_max 1.189 (≤ 1.050), loi 7.235 (≤ 2.000)
- nam_tay/leftThumbDistal: v_min 0.871 (≥ 0.930)
- nam_tay/rightIndexProximal: v_max 1.157 (≤ 1.050), lat 22 (≤ 0), loi 14.739 (≤ 2.000)
- nam_tay/rightIndexIntermediate: v_min 0.701 (≥ 0.930)
- nam_tay/rightIndexDistal: v_min 0.821 (≥ 0.930)
- nam_tay/rightMiddleProximal: lat 22 (≤ 0)
- nam_tay/rightMiddleIntermediate: v_min 0.724 (≥ 0.930), lat 3 (≤ 0)
- nam_tay/rightMiddleDistal: v_min 0.826 (≥ 0.930)
- nam_tay/rightRingProximal: v_min 0.857 (≥ 0.930), lat 22 (≤ 0), loi 3.369 (≤ 2.000)
- nam_tay/rightRingIntermediate: v_min 0.823 (≥ 0.930)
- nam_tay/rightRingDistal: v_min 0.835 (≥ 0.930)
- nam_tay/rightLittleProximal: lat 22 (≤ 0)
- nam_tay/rightLittleIntermediate: v_min 0.844 (≥ 0.930), lat 11 (≤ 0)
- nam_tay/rightLittleDistal: v_min 0.839 (≥ 0.930)
- nam_tay/rightThumbProximal: v_max 1.191 (≤ 1.050), loi 7.235 (≤ 2.000)
- nam_tay/rightThumbDistal: v_min 0.871 (≥ 0.930)

### [B_GOC] (b) rig gốc: + knee/thigh-lateral/medial gốc + trộn DQS theo đỉnh CharMorph

P 11/67 · nắm tay 2/30 · lệch T/P 2.611 mm · |V thân−1| 0.02987 · toàn cục trượt ["lech_trai_phai_mm", "the_tich_than"]

- khuyu_70/leftLowerArm: v_min 0.964 (≥ 0.970)
- khuyu_70/rightLowerArm: v_min 0.964 (≥ 0.970)
- khuyu_90/leftLowerArm: v_min 0.943 (≥ 0.950), lat 14 (≤ 0), xuyen 20 (≤ 5), nep 15 (≤ 5)
- khuyu_90/rightLowerArm: v_min 0.943 (≥ 0.950), lat 15 (≤ 0), xuyen 21 (≤ 5), nep 13 (≤ 5)
- khuyu_120/leftLowerArm: v_min 0.912 (≥ 0.950), lat 46 (≤ 5), xuyen 82 (≤ 10), nep 19 (≤ 10)
- khuyu_120/rightLowerArm: v_min 0.911 (≥ 0.950), lat 48 (≤ 5), xuyen 83 (≤ 10), nep 19 (≤ 10)
- khuyu_140/leftLowerArm: v_min 0.891 (≥ 0.950), lat 58 (≤ 10), xuyen 85 (≤ 20)
- khuyu_140/rightLowerArm: v_min 0.891 (≥ 0.950), lat 57 (≤ 10), xuyen 88 (≤ 20)
- goi_120/leftLowerLeg: v_min 0.755 (≥ 0.950), lat 41 (≤ 5), bep05 220 (≤ 40)
- goi_120/rightLowerLeg: v_min 0.754 (≥ 0.950), lat 43 (≤ 5), bep05 223 (≤ 40)
- hang_90/leftUpperLeg: v_max 1.065 (≤ 1.050), lat 147 (≤ 20), xuyen 163 (≤ 30), bep05 137 (≤ 60)
- hang_90/rightUpperLeg: v_max 1.065 (≤ 1.050), lat 152 (≤ 20), xuyen 167 (≤ 30), bep05 138 (≤ 60)
- vai_90/leftUpperArm: v_min 0.910 (≥ 0.970), gian2 17 (≤ 10)
- vai_90/rightUpperArm: v_min 0.889 (≥ 0.970)
- vai_150/leftUpperArm: v_min 0.910 (≥ 0.950), bep05 105 (≤ 37), canh_max 7.212 (≤ 3.000), canh_min 0.253 (≥ 0.430)
- vai_150/rightUpperArm: v_min 0.879 (≥ 0.950), bep05 104 (≤ 37), canh_max 5.495 (≤ 3.000), canh_min 0.253 (≥ 0.430)
- co_cui_40/neck: bep05 13 (≤ 12)
- co_cui_40/head: bep05 13 (≤ 12)
- co_xoay_40/neck: bep05 15 (≤ 12)
- co_xoay_40/head: bep05 15 (≤ 12)
- co_nghieng_40/neck: lat 2 (≤ 0)
- co_nghieng_40/head: lat 2 (≤ 0)
- ngoi_xom/leftUpperLeg: v_max 1.062 (≤ 1.050), lat 264 (≤ 20), xuyen 259 (≤ 30)
- ngoi_xom/rightUpperLeg: v_max 1.063 (≤ 1.050), lat 265 (≤ 20), xuyen 271 (≤ 30)
- ngoi_xom/leftLowerLeg: v_min 0.689 (≥ 0.950), lat 99 (≤ 20), xuyen 59 (≤ 30), bep05 263 (≤ 60)
- ngoi_xom/rightLowerLeg: v_min 0.688 (≥ 0.950), lat 101 (≤ 20), xuyen 63 (≤ 30), bep05 263 (≤ 60)
- ngoi_xom/leftFoot: bep05 77 (≤ 60)
- ngoi_xom/rightFoot: bep05 78 (≤ 60)
- nam_tay/leftIndexProximal: v_max 1.157 (≤ 1.050), lat 17 (≤ 0), loi 14.739 (≤ 2.000)
- nam_tay/leftIndexIntermediate: v_min 0.703 (≥ 0.930)
- nam_tay/leftIndexDistal: v_min 0.821 (≥ 0.930)
- nam_tay/leftMiddleProximal: lat 17 (≤ 0)
- nam_tay/leftMiddleIntermediate: v_min 0.724 (≥ 0.930), lat 5 (≤ 0)
- nam_tay/leftMiddleDistal: v_min 0.825 (≥ 0.930)
- nam_tay/leftRingProximal: v_min 0.859 (≥ 0.930), lat 17 (≤ 0), loi 3.369 (≤ 2.000)
- nam_tay/leftRingIntermediate: v_min 0.822 (≥ 0.930)
- nam_tay/leftRingDistal: v_min 0.836 (≥ 0.930)
- nam_tay/leftLittleProximal: lat 17 (≤ 0)
- nam_tay/leftLittleIntermediate: v_min 0.844 (≥ 0.930), lat 7 (≤ 0)
- nam_tay/leftLittleDistal: v_min 0.838 (≥ 0.930)
- nam_tay/leftThumbProximal: v_max 1.189 (≤ 1.050), loi 7.235 (≤ 2.000)
- nam_tay/leftThumbDistal: v_min 0.871 (≥ 0.930)
- nam_tay/rightIndexProximal: v_max 1.157 (≤ 1.050), lat 22 (≤ 0), loi 14.739 (≤ 2.000)
- nam_tay/rightIndexIntermediate: v_min 0.701 (≥ 0.930)
- nam_tay/rightIndexDistal: v_min 0.821 (≥ 0.930)
- nam_tay/rightMiddleProximal: lat 22 (≤ 0)
- nam_tay/rightMiddleIntermediate: v_min 0.724 (≥ 0.930), lat 3 (≤ 0)
- nam_tay/rightMiddleDistal: v_min 0.826 (≥ 0.930)
- nam_tay/rightRingProximal: v_min 0.857 (≥ 0.930), lat 22 (≤ 0), loi 3.369 (≤ 2.000)
- nam_tay/rightRingIntermediate: v_min 0.823 (≥ 0.930)
- nam_tay/rightRingDistal: v_min 0.835 (≥ 0.930)
- nam_tay/rightLittleProximal: lat 22 (≤ 0)
- nam_tay/rightLittleIntermediate: v_min 0.844 (≥ 0.930), lat 11 (≤ 0)
- nam_tay/rightLittleDistal: v_min 0.839 (≥ 0.930)
- nam_tay/rightThumbProximal: v_max 1.191 (≤ 1.050), loi 7.235 (≤ 2.000)
- nam_tay/rightThumbDistal: v_min 0.871 (≥ 0.930)

### [B_GOC_LBS] (b) rig gốc: + xương trợ gốc, LBS thuần

P 16/67 · nắm tay 2/30 · lệch T/P 2.609 mm · |V thân−1| 0.08682 · toàn cục trượt ["lech_trai_phai_mm", "the_tich_than"]

- khuyu_70/leftLowerArm: v_min 0.956 (≥ 0.970)
- khuyu_70/rightLowerArm: v_min 0.955 (≥ 0.970), nep 2 (≤ 1)
- khuyu_90/leftLowerArm: v_min 0.926 (≥ 0.950), lat 15 (≤ 0), xuyen 24 (≤ 5), nep 16 (≤ 5), lom -5.029 (≥ -3.000)
- khuyu_90/rightLowerArm: v_min 0.926 (≥ 0.950), lat 16 (≤ 0), xuyen 26 (≤ 5), nep 15 (≤ 5), lom -5.030 (≥ -3.000)
- khuyu_120/leftLowerArm: v_min 0.884 (≥ 0.950), lat 45 (≤ 5), xuyen 73 (≤ 10), nep 18 (≤ 10)
- khuyu_120/rightLowerArm: v_min 0.884 (≥ 0.950), lat 45 (≤ 5), xuyen 73 (≤ 10), nep 20 (≤ 10)
- khuyu_140/leftLowerArm: v_min 0.863 (≥ 0.950), r_min 0.843 (≥ 0.950), lat 48 (≤ 10), xuyen 97 (≤ 20)
- khuyu_140/rightLowerArm: v_min 0.863 (≥ 0.950), r_min 0.843 (≥ 0.950), lat 52 (≤ 10), xuyen 100 (≤ 20)
- goi_120/leftLowerLeg: v_min 0.705 (≥ 0.950), lat 22 (≤ 5), bep05 211 (≤ 40)
- goi_120/rightLowerLeg: v_min 0.705 (≥ 0.950), lat 22 (≤ 5), bep05 207 (≤ 40)
- hang_90/leftUpperLeg: v_min 0.846 (≥ 0.950), lat 129 (≤ 20), xuyen 133 (≤ 30), bep05 183 (≤ 60)
- hang_90/rightUpperLeg: v_min 0.844 (≥ 0.950), lat 130 (≤ 20), xuyen 137 (≤ 30), bep05 183 (≤ 60)
- vai_90/leftUpperArm: v_min 0.862 (≥ 0.970), gian2 15 (≤ 10)
- vai_90/rightUpperArm: v_min 0.837 (≥ 0.970)
- vai_150/leftUpperArm: v_min 0.786 (≥ 0.950), bep05 124 (≤ 37), canh_max 6.016 (≤ 3.000), canh_min 0.123 (≥ 0.430)
- vai_150/rightUpperArm: v_min 0.741 (≥ 0.950), bep05 117 (≤ 37), canh_max 4.539 (≤ 3.000), canh_min 0.123 (≥ 0.430)
- co_ngua_40/neck: v_min 0.961 (≥ 0.970)
- ngoi_xom/leftUpperLeg: v_min 0.720 (≥ 0.950), lat 188 (≤ 20), xuyen 161 (≤ 30), bep05 190 (≤ 60)
- ngoi_xom/rightUpperLeg: v_min 0.718 (≥ 0.950), lat 193 (≤ 20), xuyen 164 (≤ 30), bep05 201 (≤ 60)
- ngoi_xom/leftLowerLeg: v_min 0.649 (≥ 0.950), lat 50 (≤ 20), xuyen 53 (≤ 30), bep05 248 (≤ 60)
- ngoi_xom/rightLowerLeg: v_min 0.648 (≥ 0.950), lat 55 (≤ 20), xuyen 55 (≤ 30), bep05 248 (≤ 60)
- ngoi_xom/leftFoot: bep05 64 (≤ 60)
- ngoi_xom/rightFoot: bep05 64 (≤ 60)
- nam_tay/leftIndexProximal: lat 70 (≤ 0), loi 13.339 (≤ 2.000)
- nam_tay/leftIndexIntermediate: v_min 0.489 (≥ 0.930), lat 10 (≤ 0)
- nam_tay/leftIndexDistal: v_min 0.748 (≥ 0.930)
- nam_tay/leftMiddleProximal: v_min 0.812 (≥ 0.930), lat 70 (≤ 0)
- nam_tay/leftMiddleIntermediate: v_min 0.554 (≥ 0.930), lat 22 (≤ 0)
- nam_tay/leftMiddleDistal: v_min 0.748 (≥ 0.930)
- nam_tay/leftRingProximal: v_min 0.707 (≥ 0.930), lat 70 (≤ 0), loi 3.226 (≤ 2.000)
- nam_tay/leftRingIntermediate: v_min 0.605 (≥ 0.930), lat 16 (≤ 0)
- nam_tay/leftRingDistal: v_min 0.758 (≥ 0.930)
- nam_tay/leftLittleProximal: v_min 0.766 (≥ 0.930), lat 59 (≤ 0)
- nam_tay/leftLittleIntermediate: v_min 0.650 (≥ 0.930), lat 14 (≤ 0)
- nam_tay/leftLittleDistal: v_min 0.739 (≥ 0.930)
- nam_tay/leftThumbProximal: v_max 1.200 (≤ 1.050), loi 7.320 (≤ 2.000)
- nam_tay/leftThumbDistal: v_min 0.822 (≥ 0.930)
- nam_tay/rightIndexProximal: lat 76 (≤ 0), loi 13.339 (≤ 2.000)
- nam_tay/rightIndexIntermediate: v_min 0.488 (≥ 0.930), lat 15 (≤ 0)
- nam_tay/rightIndexDistal: v_min 0.748 (≥ 0.930)
- nam_tay/rightMiddleProximal: v_min 0.818 (≥ 0.930), lat 76 (≤ 0)
- nam_tay/rightMiddleIntermediate: v_min 0.554 (≥ 0.930), lat 22 (≤ 0)
- nam_tay/rightMiddleDistal: v_min 0.750 (≥ 0.930)
- nam_tay/rightRingProximal: v_min 0.707 (≥ 0.930), lat 76 (≤ 0), loi 3.226 (≤ 2.000)
- nam_tay/rightRingIntermediate: v_min 0.607 (≥ 0.930), lat 15 (≤ 0)
- nam_tay/rightRingDistal: v_min 0.758 (≥ 0.930)
- nam_tay/rightLittleProximal: v_min 0.769 (≥ 0.930), lat 60 (≤ 0)
- nam_tay/rightLittleIntermediate: v_min 0.646 (≥ 0.930), lat 15 (≤ 0)
- nam_tay/rightLittleDistal: v_min 0.739 (≥ 0.930)
- nam_tay/rightThumbProximal: v_max 1.199 (≤ 1.050), loi 7.320 (≤ 2.000)
- nam_tay/rightThumbDistal: v_min 0.822 (≥ 0.930)

### [C_A18] (c) A18T: da gốc Rigify gộp 54 xương, LBS (rig A18 dùng LBS)

P 11/67 · nắm tay 1/30 · lệch T/P 0.000 mm · |V thân−1| 0.05067 · toàn cục trượt ["the_tich_than"]

- khuyu_45/leftLowerArm: v_min 0.969 (≥ 0.970)
- khuyu_45/rightLowerArm: v_min 0.969 (≥ 0.970)
- khuyu_70/leftLowerArm: v_min 0.930 (≥ 0.970), lat 1 (≤ 0), xuyen 1 (≤ 0), nep 8 (≤ 1)
- khuyu_70/rightLowerArm: v_min 0.930 (≥ 0.970), lat 1 (≤ 0), xuyen 1 (≤ 0), nep 8 (≤ 1)
- khuyu_90/leftLowerArm: v_min 0.896 (≥ 0.950), lat 20 (≤ 0), xuyen 36 (≤ 5), nep 27 (≤ 5), lom -8.429 (≥ -2.920)
- khuyu_90/rightLowerArm: v_min 0.896 (≥ 0.950), lat 20 (≤ 0), xuyen 36 (≤ 5), nep 26 (≤ 5), lom -8.400 (≥ -2.920)
- khuyu_120/leftLowerArm: v_min 0.852 (≥ 0.950), lat 33 (≤ 5), xuyen 60 (≤ 10), nep 35 (≤ 10)
- khuyu_120/rightLowerArm: v_min 0.852 (≥ 0.950), lat 33 (≤ 5), xuyen 58 (≤ 10), nep 36 (≤ 10)
- khuyu_140/leftLowerArm: v_min 0.831 (≥ 0.950), lat 35 (≤ 10), xuyen 92 (≤ 20)
- khuyu_140/rightLowerArm: v_min 0.831 (≥ 0.950), lat 35 (≤ 10), xuyen 92 (≤ 20)
- goi_120/leftLowerLeg: v_min 0.882 (≥ 0.950), lat 49 (≤ 5), bep05 120 (≤ 40)
- goi_120/rightLowerLeg: v_min 0.882 (≥ 0.950), lat 49 (≤ 5), bep05 120 (≤ 40)
- hang_90/leftUpperLeg: v_min 0.903 (≥ 0.950), lat 68 (≤ 20), xuyen 99 (≤ 30), bep05 87 (≤ 60)
- hang_90/rightUpperLeg: v_min 0.903 (≥ 0.950), lat 68 (≤ 20), xuyen 99 (≤ 30), bep05 86 (≤ 60)
- vai_90/leftUpperArm: v_max 1.092 (≤ 1.030), gian2 17 (≤ 10)
- vai_90/rightUpperArm: v_max 1.080 (≤ 1.030), gian2 18 (≤ 10)
- vai_150/leftUpperArm: v_min 0.945 (≥ 0.950), bep05 41 (≤ 37), canh_max 3.529 (≤ 3.000), canh_min 0.302 (≥ 0.430)
- vai_150/rightUpperArm: v_min 0.929 (≥ 0.950), bep05 40 (≤ 37), canh_max 3.522 (≤ 3.000), canh_min 0.304 (≥ 0.430)
- co_cui_40/head: v_max 1.041 (≤ 1.030)
- co_ngua_40/head: v_min 0.946 (≥ 0.970)
- co_nghieng_40/neck: bep05 31 (≤ 12)
- co_nghieng_40/head: bep05 31 (≤ 12)
- ngoi_xom/leftUpperLeg: v_min 0.862 (≥ 0.950), lat 98 (≤ 20), xuyen 135 (≤ 30)
- ngoi_xom/rightUpperLeg: v_min 0.862 (≥ 0.950), lat 98 (≤ 20), xuyen 135 (≤ 30)
- ngoi_xom/leftLowerLeg: v_min 0.868 (≥ 0.950), lat 62 (≤ 20), xuyen 52 (≤ 30), bep05 112 (≤ 60)
- ngoi_xom/rightLowerLeg: v_min 0.868 (≥ 0.950), lat 62 (≤ 20), xuyen 52 (≤ 30), bep05 112 (≤ 60)
- van_than_45/chest: v_min 0.969 (≥ 0.970)
- nam_tay/leftIndexProximal: v_min 0.923 (≥ 0.930), lat 100 (≤ 0)
- nam_tay/leftIndexIntermediate: v_max 1.105 (≤ 1.050), lat 4 (≤ 0), loi 6.036 (≤ 1.946)
- nam_tay/leftIndexDistal: lat 1 (≤ 0), loi 2.793 (≤ 1.946)
- nam_tay/leftMiddleProximal: lat 106 (≤ 0), loi 4.036 (≤ 1.946)
- nam_tay/leftMiddleIntermediate: lat 3 (≤ 0)
- nam_tay/leftMiddleDistal: v_min 0.855 (≥ 0.930), lat 1 (≤ 0), loi 3.504 (≤ 1.946)
- nam_tay/leftRingProximal: v_min 0.829 (≥ 0.930), lat 105 (≤ 0)
- nam_tay/leftRingIntermediate: v_min 0.844 (≥ 0.930)
- nam_tay/leftRingDistal: v_min 0.851 (≥ 0.930), lat 4 (≤ 0)
- nam_tay/leftLittleProximal: v_min 0.741 (≥ 0.930), lat 100 (≤ 0)
- nam_tay/leftLittleIntermediate: v_min 0.631 (≥ 0.930), lat 6 (≤ 0)
- nam_tay/leftLittleDistal: v_min 0.746 (≥ 0.930), loi 2.089 (≤ 1.946)
- nam_tay/leftThumbMetacarpal: lat 1 (≤ 0)
- nam_tay/leftThumbProximal: v_min 0.810 (≥ 0.930), loi 3.713 (≤ 1.946)
- nam_tay/leftThumbDistal: v_min 0.867 (≥ 0.930)
- nam_tay/rightIndexProximal: v_min 0.921 (≥ 0.930), lat 97 (≤ 0)
- nam_tay/rightIndexIntermediate: v_max 1.063 (≤ 1.050), lat 4 (≤ 0), loi 5.346 (≤ 1.946)
- nam_tay/rightIndexDistal: loi 3.035 (≤ 1.946)
- nam_tay/rightMiddleProximal: v_min 0.893 (≥ 0.930), lat 104 (≤ 0), loi 5.344 (≤ 1.946)
- nam_tay/rightMiddleDistal: v_min 0.872 (≥ 0.930), lat 1 (≤ 0), loi 3.985 (≤ 1.946)
- nam_tay/rightRingProximal: v_min 0.840 (≥ 0.930), lat 103 (≤ 0)
- nam_tay/rightRingIntermediate: v_min 0.841 (≥ 0.930)
- nam_tay/rightRingDistal: v_min 0.852 (≥ 0.930), lat 4 (≤ 0)
- nam_tay/rightLittleProximal: v_min 0.752 (≥ 0.930), lat 98 (≤ 0)
- nam_tay/rightLittleIntermediate: v_min 0.654 (≥ 0.930), lat 5 (≤ 0)
- nam_tay/rightLittleDistal: v_min 0.733 (≥ 0.930), loi 2.083 (≤ 1.946)
- nam_tay/rightThumbMetacarpal: lat 1 (≤ 0)
- nam_tay/rightThumbProximal: v_min 0.816 (≥ 0.930), loi 3.643 (≤ 1.946)
- nam_tay/rightThumbDistal: v_min 0.869 (≥ 0.930)

### [C_A18_DQS] (c) A18T như trên, DQS (thông tin)

P 13/67 · nắm tay 0/30 · lệch T/P 0.000 mm · |V thân−1| 0.06309 · toàn cục trượt ["the_tich_than"]

- khuyu_70/leftLowerArm: v_min 0.952 (≥ 0.970), lat 1 (≤ 0), xuyen 1 (≤ 0), nep 5 (≤ 1)
- khuyu_70/rightLowerArm: v_min 0.952 (≥ 0.970), lat 1 (≤ 0), xuyen 1 (≤ 0), nep 5 (≤ 1)
- khuyu_90/leftLowerArm: v_min 0.932 (≥ 0.950), lat 20 (≤ 0), xuyen 31 (≤ 5), nep 28 (≤ 5)
- khuyu_90/rightLowerArm: v_min 0.932 (≥ 0.950), lat 20 (≤ 0), xuyen 30 (≤ 5), nep 25 (≤ 5)
- khuyu_120/leftLowerArm: v_min 0.902 (≥ 0.950), lat 30 (≤ 5), xuyen 59 (≤ 10), nep 33 (≤ 10)
- khuyu_120/rightLowerArm: v_min 0.901 (≥ 0.950), lat 30 (≤ 5), xuyen 59 (≤ 10), nep 33 (≤ 10)
- khuyu_140/leftLowerArm: v_min 0.881 (≥ 0.950), lat 39 (≤ 10), xuyen 70 (≤ 20)
- khuyu_140/rightLowerArm: v_min 0.881 (≥ 0.950), lat 39 (≤ 10), xuyen 70 (≤ 20)
- goi_120/leftLowerLeg: v_min 0.945 (≥ 0.950), lat 34 (≤ 5), gian2 19 (≤ 15), bep05 96 (≤ 40)
- goi_120/rightLowerLeg: v_min 0.945 (≥ 0.950), lat 34 (≤ 5), gian2 19 (≤ 15), bep05 96 (≤ 40)
- hang_90/leftUpperLeg: lat 46 (≤ 20), xuyen 98 (≤ 30), bep05 66 (≤ 60)
- hang_90/rightUpperLeg: lat 46 (≤ 20), xuyen 100 (≤ 30), bep05 65 (≤ 60)
- vai_90/leftUpperArm: v_max 1.314 (≤ 1.030), gian2 31 (≤ 10)
- vai_90/rightUpperArm: v_max 1.304 (≤ 1.030), gian2 31 (≤ 10)
- vai_150/leftUpperArm: v_max 1.712 (≤ 1.050), canh_max 5.455 (≤ 3.000)
- vai_150/rightUpperArm: v_max 1.695 (≤ 1.050), canh_max 5.443 (≤ 3.000)
- co_cui_40/head: v_max 1.048 (≤ 1.030)
- co_ngua_40/head: v_min 0.952 (≥ 0.970)
- co_nghieng_40/neck: bep05 30 (≤ 12)
- co_nghieng_40/head: bep05 30 (≤ 12)
- ngoi_xom/leftUpperLeg: lat 87 (≤ 20), xuyen 129 (≤ 30)
- ngoi_xom/rightUpperLeg: lat 87 (≤ 20), xuyen 127 (≤ 30)
- ngoi_xom/leftLowerLeg: v_min 0.935 (≥ 0.950), lat 58 (≤ 20), xuyen 47 (≤ 30), bep05 89 (≤ 60)
- ngoi_xom/rightLowerLeg: v_min 0.935 (≥ 0.950), lat 58 (≤ 20), xuyen 47 (≤ 30), bep05 89 (≤ 60)
- nam_tay/leftIndexProximal: v_min 0.920 (≥ 0.930), lat 93 (≤ 0)
- nam_tay/leftIndexIntermediate: v_max 1.424 (≤ 1.050), lat 6 (≤ 0), loi 5.688 (≤ 1.946)
- nam_tay/leftIndexDistal: v_max 1.505 (≤ 1.050), lat 2 (≤ 0), loi 4.912 (≤ 1.946)
- nam_tay/leftMiddleProximal: v_max 1.178 (≤ 1.050), lat 97 (≤ 0), loi 3.669 (≤ 1.946)
- nam_tay/leftMiddleIntermediate: v_max 1.856 (≤ 1.050), lat 2 (≤ 0), loi 2.552 (≤ 1.946)
- nam_tay/leftMiddleDistal: v_max 1.228 (≤ 1.050), lat 1 (≤ 0), loi 5.433 (≤ 1.946)
- nam_tay/leftRingProximal: lat 96 (≤ 0)
- nam_tay/leftRingIntermediate: lat 2 (≤ 0), loi 2.400 (≤ 1.946)
- nam_tay/leftRingDistal: v_max 1.184 (≤ 1.050), lat 1 (≤ 0), loi 2.584 (≤ 1.946)
- nam_tay/leftLittleProximal: v_min 0.893 (≥ 0.930), lat 92 (≤ 0), loi 1.991 (≤ 1.946)
- nam_tay/leftLittleIntermediate: v_min 0.770 (≥ 0.930), lat 5 (≤ 0)
- nam_tay/leftLittleDistal: v_min 0.859 (≥ 0.930), loi 2.105 (≤ 1.946)
- nam_tay/leftThumbMetacarpal: lat 1 (≤ 0)
- nam_tay/leftThumbProximal: v_min 0.842 (≥ 0.930), loi 4.106 (≤ 1.946)
- nam_tay/leftThumbDistal: loi 2.209 (≤ 1.946)
- nam_tay/rightIndexProximal: v_min 0.917 (≥ 0.930), lat 95 (≤ 0)
- nam_tay/rightIndexIntermediate: v_max 1.404 (≤ 1.050), lat 7 (≤ 0), loi 5.074 (≤ 1.946)
- nam_tay/rightIndexDistal: v_max 1.487 (≤ 1.050), lat 2 (≤ 0), loi 4.951 (≤ 1.946)
- nam_tay/rightMiddleProximal: v_max 1.070 (≤ 1.050), lat 101 (≤ 0), loi 4.938 (≤ 1.946)
- nam_tay/rightMiddleIntermediate: v_max 1.926 (≤ 1.050), loi 2.650 (≤ 1.946)
- nam_tay/rightMiddleDistal: v_max 1.325 (≤ 1.050), lat 2 (≤ 0), loi 6.958 (≤ 1.946)
- nam_tay/rightRingProximal: lat 100 (≤ 0)
- nam_tay/rightRingIntermediate: lat 4 (≤ 0), loi 2.573 (≤ 1.946)
- nam_tay/rightRingDistal: v_max 1.208 (≤ 1.050), loi 2.779 (≤ 1.946)
- nam_tay/rightLittleProximal: v_min 0.900 (≥ 0.930), lat 97 (≤ 0), loi 2.180 (≤ 1.946)
- nam_tay/rightLittleIntermediate: v_min 0.775 (≥ 0.930), lat 4 (≤ 0)
- nam_tay/rightLittleDistal: v_min 0.848 (≥ 0.930)
- nam_tay/rightThumbMetacarpal: lat 1 (≤ 0)
- nam_tay/rightThumbProximal: v_min 0.847 (≥ 0.930), loi 4.034 (≤ 1.946)
- nam_tay/rightThumbDistal: loi 2.163 (≤ 1.946)

## Bảng 18 ô × chỉ số có ngưỡng P (`*` = trượt)

| ô | chỉ số | ngưỡng | APP | APP_E | A14 | AV1 | B_LBS | B_DQS | B_GOC | B_GOC_LBS | C_A18 | C_A18_DQS |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| hang_90/leftUpperLeg | v_min | ≥ 0.950 | 1.001 | 1.001 | 0.998 | 0.998 | 0.810 * | 1.085 | 1.065 | 0.846 * | 0.903 * | 0.978 |
| hang_90/leftUpperLeg | v_max | ≤ 1.050 | 1.001 | 1.001 | 0.998 | 0.998 | 0.810 | 1.085 * | 1.065 * | 0.846 | 0.903 | 0.978 |
| hang_90/leftUpperLeg | lat | ≤ 20 | 47 * | 47 * | 47 * | 47 * | 123 * | 75 * | 147 * | 129 * | 68 * | 46 * |
| hang_90/leftUpperLeg | xuyen | ≤ 30 | 91 * | 91 * | 89 * | 89 * | 130 * | 135 * | 163 * | 133 * | 99 * | 98 * |
| hang_90/leftUpperLeg | bep05 | ≤ 60 | 97 * | 97 * | 96 * | 96 * | 179 * | 112 * | 137 * | 183 * | 87 * | 66 * |
| hang_90/rightUpperLeg | v_min | ≥ 0.950 | 1.000 | 1.000 | 0.998 | 0.998 | 0.809 * | 1.084 | 1.065 | 0.844 * | 0.903 * | 0.978 |
| hang_90/rightUpperLeg | v_max | ≤ 1.050 | 1.000 | 1.000 | 0.998 | 0.998 | 0.809 | 1.084 * | 1.065 * | 0.844 | 0.903 | 0.978 |
| hang_90/rightUpperLeg | lat | ≤ 20 | 49 * | 49 * | 49 * | 49 * | 127 * | 77 * | 152 * | 130 * | 68 * | 46 * |
| hang_90/rightUpperLeg | xuyen | ≤ 30 | 83 * | 83 * | 80 * | 80 * | 134 * | 135 * | 167 * | 137 * | 99 * | 100 * |
| hang_90/rightUpperLeg | bep05 | ≤ 60 | 102 * | 102 * | 100 * | 100 * | 181 * | 114 * | 138 * | 183 * | 86 * | 65 * |
| ngoi_xom/leftUpperLeg | v_min | ≥ 0.950 | 1.001 | 1.001 | 0.993 | 0.993 | 0.679 * | 1.113 | 1.062 | 0.720 * | 0.862 * | 0.969 |
| ngoi_xom/leftUpperLeg | v_max | ≤ 1.050 | 1.001 | 1.001 | 0.993 | 0.993 | 0.679 | 1.113 * | 1.062 * | 0.720 | 0.862 | 0.969 |
| ngoi_xom/leftUpperLeg | lat | ≤ 20 | 105 * | 105 * | 103 * | 103 * | 189 * | 118 * | 264 * | 188 * | 98 * | 87 * |
| ngoi_xom/leftUpperLeg | xuyen | ≤ 30 | 227 * | 227 * | 233 * | 233 * | 156 * | 231 * | 259 * | 161 * | 135 * | 129 * |
| ngoi_xom/leftUpperLeg | bep05 | ≤ 60 | 129 * | 129 * | 130 * | 130 * | 226 * | 91 * | 58 | 190 * | 52 | 48 |
| ngoi_xom/rightUpperLeg | v_min | ≥ 0.950 | 1.000 | 1.000 | 0.993 | 0.993 | 0.678 * | 1.113 | 1.063 | 0.718 * | 0.862 * | 0.969 |
| ngoi_xom/rightUpperLeg | v_max | ≤ 1.050 | 1.000 | 1.000 | 0.993 | 0.993 | 0.678 | 1.113 * | 1.063 * | 0.718 | 0.862 | 0.969 |
| ngoi_xom/rightUpperLeg | lat | ≤ 20 | 108 * | 108 * | 107 * | 107 * | 186 * | 118 * | 265 * | 193 * | 98 * | 87 * |
| ngoi_xom/rightUpperLeg | xuyen | ≤ 30 | 231 * | 231 * | 237 * | 237 * | 160 * | 232 * | 271 * | 164 * | 135 * | 127 * |
| ngoi_xom/rightUpperLeg | bep05 | ≤ 60 | 134 * | 134 * | 134 * | 134 * | 224 * | 93 * | 59 | 201 * | 53 | 48 |
| vai_150/leftUpperArm | v_min | ≥ 0.950 | 0.970 | 0.970 | 0.963 | 0.986 | 0.786 * | 0.910 * | 0.910 * | 0.786 * | 0.945 * | 1.712 |
| vai_150/leftUpperArm | v_max | ≤ 1.050 | 0.970 | 0.970 | 0.963 | 0.986 | 0.786 | 0.910 | 0.910 | 0.786 | 0.945 | 1.712 * |
| vai_150/leftUpperArm | bep05 | ≤ 37 | 66 * | 66 * | 66 * | 67 * | 124 * | 105 * | 105 * | 124 * | 41 * | 1 |
| vai_150/leftUpperArm | canh_max | ≤ 3.000 | 4.193 * | 4.193 * | 4.176 * | 4.233 * | 6.016 * | 7.212 * | 7.212 * | 6.016 * | 3.529 * | 5.455 * |
| vai_150/leftUpperArm | canh_min | ≥ 0.430 | 0.297 * | 0.297 * | 0.299 * | 0.292 * | 0.123 * | 0.253 * | 0.253 * | 0.123 * | 0.302 * | 0.541 |
| vai_150/rightUpperArm | v_min | ≥ 0.950 | 1.001 | 1.001 | 0.937 * | 0.937 * | 0.741 * | 0.879 * | 0.879 * | 0.741 * | 0.929 * | 1.695 |
| vai_150/rightUpperArm | v_max | ≤ 1.050 | 1.001 | 1.001 | 0.937 | 0.937 | 0.741 | 0.879 | 0.879 | 0.741 | 0.929 | 1.695 * |
| vai_150/rightUpperArm | bep05 | ≤ 37 | 55 * | 55 * | 63 * | 63 * | 117 * | 104 * | 104 * | 117 * | 40 * | 1 |
| vai_150/rightUpperArm | canh_max | ≤ 3.000 | 2.606 | 2.606 | 2.532 | 2.532 | 4.539 * | 5.495 * | 5.495 * | 4.539 * | 3.522 * | 5.443 * |
| vai_150/rightUpperArm | canh_min | ≥ 0.430 | 0.307 * | 0.307 * | 0.334 * | 0.334 * | 0.123 * | 0.253 * | 0.253 * | 0.123 * | 0.304 * | 0.544 |
| nam_tay/leftIndexProximal | v_min | ≥ 0.930 | 0.979 | 1.036 | 0.979 | 0.979 | 0.979 | 1.157 | 1.157 | 0.979 | 0.923 * | 0.920 * |
| nam_tay/leftIndexProximal | v_max | ≤ 1.050 | 0.979 | 1.036 | 0.979 | 0.979 | 0.979 | 1.157 * | 1.157 * | 0.979 | 0.923 | 0.920 |
| nam_tay/leftIndexProximal | lat | ≤ 0 | 70 * | 6 * | 70 * | 70 * | 70 * | 17 * | 17 * | 70 * | 100 * | 93 * |
| nam_tay/leftIndexProximal | loi | ≤ 2.000 | 13.339 * | 12.687 * | 13.339 * | 13.339 * | 13.339 * | 14.739 * | 14.739 * | 13.339 * | 0.754 | 0.700 |
| nam_tay/leftMiddleProximal | v_min | ≥ 0.930 | 0.812 * | 0.834 * | 0.812 * | 0.812 * | 0.812 * | 0.959 | 0.959 | 0.812 * | 1.001 | 1.178 |
| nam_tay/leftMiddleProximal | v_max | ≤ 1.050 | 0.812 | 0.834 | 0.812 | 0.812 | 0.812 | 0.959 | 0.959 | 0.812 | 1.001 | 1.178 * |
| nam_tay/leftMiddleProximal | lat | ≤ 0 | 70 * | 6 * | 70 * | 70 * | 70 * | 17 * | 17 * | 70 * | 106 * | 97 * |
| nam_tay/leftMiddleProximal | loi | ≤ 2.000 | 0.007 | 1.254 | 0.007 | 0.007 | 0.007 | 0.593 | 0.593 | 0.007 | 4.036 * | 3.669 * |
| nam_tay/leftRingProximal | v_min | ≥ 0.930 | 0.707 * | 0.888 * | 0.707 * | 0.707 * | 0.707 * | 0.859 * | 0.859 * | 0.707 * | 0.829 * | 0.939 |
| nam_tay/leftRingProximal | v_max | ≤ 1.050 | 0.707 | 0.888 | 0.707 | 0.707 | 0.707 | 0.859 | 0.859 | 0.707 | 0.829 | 0.939 |
| nam_tay/leftRingProximal | lat | ≤ 0 | 70 * | 6 * | 70 * | 70 * | 70 * | 17 * | 17 * | 70 * | 105 * | 96 * |
| nam_tay/leftRingProximal | loi | ≤ 2.000 | 3.226 * | 3.188 * | 3.226 * | 3.226 * | 3.226 * | 3.369 * | 3.369 * | 3.226 * | 1.555 | 1.817 |
| nam_tay/leftLittleProximal | v_min | ≥ 0.930 | 0.766 * | 0.880 * | 0.766 * | 0.766 * | 0.766 * | 0.933 | 0.933 | 0.766 * | 0.741 * | 0.893 * |
| nam_tay/leftLittleProximal | v_max | ≤ 1.050 | 0.766 | 0.880 | 0.766 | 0.766 | 0.766 | 0.933 | 0.933 | 0.766 | 0.741 | 0.893 |
| nam_tay/leftLittleProximal | lat | ≤ 0 | 59 * | 6 * | 59 * | 59 * | 59 * | 17 * | 17 * | 59 * | 100 * | 92 * |
| nam_tay/leftLittleProximal | loi | ≤ 2.000 | 0.000 | 2.916 * | 0.000 | 0.000 | 0.000 | 0.526 | 0.526 | 0.000 | 1.329 | 1.991 * |
| nam_tay/leftThumbMetacarpal | v_min | ≥ 0.930 | 0.940 | 0.900 * | 0.940 | 0.940 | 0.940 | 0.967 | 0.967 | 0.940 | 0.941 | 0.977 |
| nam_tay/leftThumbMetacarpal | v_max | ≤ 1.050 | 0.940 | 0.900 | 0.940 | 0.940 | 0.940 | 0.967 | 0.967 | 0.940 | 0.941 | 0.977 |
| nam_tay/leftThumbMetacarpal | lat | ≤ 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 * | 1 * |
| nam_tay/leftThumbMetacarpal | loi | ≤ 2.000 | -0.000 | -0.032 | -0.000 | -0.000 | -0.000 | 0.000 | 0.000 | -0.000 | 0.652 | 1.075 |
| nam_tay/leftThumbProximal | v_min | ≥ 0.930 | 1.200 | 1.490 | 1.200 | 1.200 | 1.200 | 1.189 | 1.189 | 1.200 | 0.810 * | 0.842 * |
| nam_tay/leftThumbProximal | v_max | ≤ 1.050 | 1.200 * | 1.490 * | 1.200 * | 1.200 * | 1.200 * | 1.189 * | 1.189 * | 1.200 * | 0.810 | 0.842 |
| nam_tay/leftThumbProximal | lat | ≤ 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| nam_tay/leftThumbProximal | loi | ≤ 2.000 | 7.320 * | 8.415 * | 7.320 * | 7.320 * | 7.320 * | 7.235 * | 7.235 * | 7.320 * | 3.713 * | 4.106 * |
| nam_tay/rightIndexProximal | v_min | ≥ 0.930 | 0.978 | 1.017 | 0.978 | 0.978 | 0.978 | 1.157 | 1.157 | 0.978 | 0.921 * | 0.917 * |
| nam_tay/rightIndexProximal | v_max | ≤ 1.050 | 0.978 | 1.017 | 0.978 | 0.978 | 0.978 | 1.157 * | 1.157 * | 0.978 | 0.921 | 0.917 |
| nam_tay/rightIndexProximal | lat | ≤ 0 | 76 * | 10 * | 76 * | 76 * | 76 * | 22 * | 22 * | 76 * | 97 * | 95 * |
| nam_tay/rightIndexProximal | loi | ≤ 2.000 | 13.339 * | 12.690 * | 13.339 * | 13.339 * | 13.339 * | 14.739 * | 14.739 * | 13.339 * | 0.803 | 0.748 |
| nam_tay/rightMiddleProximal | v_min | ≥ 0.930 | 0.818 * | 0.832 * | 0.818 * | 0.818 * | 0.818 * | 0.963 | 0.963 | 0.818 * | 0.893 * | 1.070 |
| nam_tay/rightMiddleProximal | v_max | ≤ 1.050 | 0.818 | 0.832 | 0.818 | 0.818 | 0.818 | 0.963 | 0.963 | 0.818 | 0.893 | 1.070 * |
| nam_tay/rightMiddleProximal | lat | ≤ 0 | 76 * | 10 * | 76 * | 76 * | 76 * | 22 * | 22 * | 76 * | 104 * | 101 * |
| nam_tay/rightMiddleProximal | loi | ≤ 2.000 | 0.007 | 1.254 | 0.007 | 0.007 | 0.007 | 0.593 | 0.593 | 0.007 | 5.344 * | 4.938 * |
| nam_tay/rightRingProximal | v_min | ≥ 0.930 | 0.707 * | 0.872 * | 0.707 * | 0.707 * | 0.707 * | 0.857 * | 0.857 * | 0.707 * | 0.840 * | 0.951 |
| nam_tay/rightRingProximal | v_max | ≤ 1.050 | 0.707 | 0.872 | 0.707 | 0.707 | 0.707 | 0.857 | 0.857 | 0.707 | 0.840 | 0.951 |
| nam_tay/rightRingProximal | lat | ≤ 0 | 76 * | 10 * | 76 * | 76 * | 76 * | 22 * | 22 * | 76 * | 103 * | 100 * |
| nam_tay/rightRingProximal | loi | ≤ 2.000 | 3.226 * | 3.188 * | 3.226 * | 3.226 * | 3.226 * | 3.369 * | 3.369 * | 3.226 * | 0.714 | 1.495 |
| nam_tay/rightLittleProximal | v_min | ≥ 0.930 | 0.769 * | 0.863 * | 0.769 * | 0.769 * | 0.769 * | 0.934 | 0.934 | 0.769 * | 0.752 * | 0.900 * |
| nam_tay/rightLittleProximal | v_max | ≤ 1.050 | 0.769 | 0.863 | 0.769 | 0.769 | 0.769 | 0.934 | 0.934 | 0.769 | 0.752 | 0.900 |
| nam_tay/rightLittleProximal | lat | ≤ 0 | 60 * | 10 * | 60 * | 60 * | 60 * | 22 * | 22 * | 60 * | 98 * | 97 * |
| nam_tay/rightLittleProximal | loi | ≤ 2.000 | 0.000 | 2.916 * | 0.000 | 0.000 | 0.000 | 0.526 | 0.526 | 0.000 | 1.458 | 2.180 * |
| nam_tay/rightThumbMetacarpal | v_min | ≥ 0.930 | 0.941 | 0.900 * | 0.941 | 0.941 | 0.941 | 0.968 | 0.968 | 0.941 | 0.937 | 0.972 |
| nam_tay/rightThumbMetacarpal | v_max | ≤ 1.050 | 0.941 | 0.900 | 0.941 | 0.941 | 0.941 | 0.968 | 0.968 | 0.941 | 0.937 | 0.972 |
| nam_tay/rightThumbMetacarpal | lat | ≤ 0 | 0 | 1 * | 0 | 0 | 0 | 0 | 0 | 0 | 1 * | 1 * |
| nam_tay/rightThumbMetacarpal | loi | ≤ 2.000 | 0.000 | -0.032 | 0.000 | 0.000 | 0.000 | 0.000 | 0.000 | 0.000 | 0.711 | 1.141 |
| nam_tay/rightThumbProximal | v_min | ≥ 0.930 | 1.199 | 1.491 | 1.199 | 1.199 | 1.199 | 1.191 | 1.191 | 1.199 | 0.816 * | 0.847 * |
| nam_tay/rightThumbProximal | v_max | ≤ 1.050 | 1.199 * | 1.491 * | 1.199 * | 1.199 * | 1.199 * | 1.191 * | 1.191 * | 1.199 * | 0.816 | 0.847 |
| nam_tay/rightThumbProximal | lat | ≤ 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| nam_tay/rightThumbProximal | loi | ≤ 2.000 | 7.320 * | 8.412 * | 7.320 * | 7.320 * | 7.320 * | 7.235 * | 7.235 * | 7.320 * | 3.643 * | 4.034 * |

## Đối chiếu 67 ô (mốc = A14, AV1, B_LBS, B_DQS, B_GOC, B_GOC_LBS, C_A18, C_A18_DQS)

#### Ô không mốc nào đạt (39)

- khuyu_120/leftLowerArm: mọi mốc trượt; chỉ số mọi mốc cùng trượt: ["v_min"]; app trượt []
- khuyu_120/rightLowerArm: mọi mốc trượt; chỉ số mọi mốc cùng trượt: ["v_min"]; app trượt []
- khuyu_140/leftLowerArm: mọi mốc trượt; chỉ số mọi mốc cùng trượt: ["v_min"]; app trượt []
- khuyu_140/rightLowerArm: mọi mốc trượt; chỉ số mọi mốc cùng trượt: ["v_min"]; app trượt []
- hang_90/leftUpperLeg: mọi mốc trượt; chỉ số mọi mốc cùng trượt: ["lat", "xuyen", "bep05"]; app trượt ["lat", "xuyen", "bep05"]
- hang_90/rightUpperLeg: mọi mốc trượt; chỉ số mọi mốc cùng trượt: ["lat", "xuyen", "bep05"]; app trượt ["lat", "xuyen", "bep05"]
- vai_90/leftUpperArm: mọi mốc trượt; chỉ số mọi mốc cùng trượt: []; app trượt []
- vai_90/rightUpperArm: mọi mốc trượt; chỉ số mọi mốc cùng trượt: []; app trượt []
- vai_150/leftUpperArm: mọi mốc trượt; chỉ số mọi mốc cùng trượt: ["canh_max"]; app trượt ["bep05", "canh_max", "canh_min"]
- vai_150/rightUpperArm: mọi mốc trượt; chỉ số mọi mốc cùng trượt: []; app trượt ["bep05", "canh_min"]
- ngoi_xom/leftUpperLeg: mọi mốc trượt; chỉ số mọi mốc cùng trượt: ["lat", "xuyen"]; app trượt ["lat", "xuyen", "bep05"]
- ngoi_xom/rightUpperLeg: mọi mốc trượt; chỉ số mọi mốc cùng trượt: ["lat", "xuyen"]; app trượt ["lat", "xuyen", "bep05"]
- nam_tay/leftIndexProximal: mọi mốc trượt; chỉ số mọi mốc cùng trượt: ["lat"]; app trượt ["lat", "loi"]
- nam_tay/leftIndexIntermediate: mọi mốc trượt; chỉ số mọi mốc cùng trượt: []; app trượt ["v_min", "lat"]
- nam_tay/leftIndexDistal: mọi mốc trượt; chỉ số mọi mốc cùng trượt: []; app trượt ["v_min"]
- nam_tay/leftMiddleProximal: mọi mốc trượt; chỉ số mọi mốc cùng trượt: ["lat"]; app trượt ["v_min", "lat"]
- nam_tay/leftMiddleIntermediate: mọi mốc trượt; chỉ số mọi mốc cùng trượt: ["lat"]; app trượt ["v_min", "lat"]
- nam_tay/leftMiddleDistal: mọi mốc trượt; chỉ số mọi mốc cùng trượt: []; app trượt ["v_min"]
- nam_tay/leftRingProximal: mọi mốc trượt; chỉ số mọi mốc cùng trượt: ["lat"]; app trượt ["v_min", "lat", "loi"]
- nam_tay/leftRingIntermediate: mọi mốc trượt; chỉ số mọi mốc cùng trượt: []; app trượt ["v_min", "lat"]
- nam_tay/leftRingDistal: mọi mốc trượt; chỉ số mọi mốc cùng trượt: []; app trượt ["v_min"]
- nam_tay/leftLittleProximal: mọi mốc trượt; chỉ số mọi mốc cùng trượt: ["lat"]; app trượt ["v_min", "lat"]
- nam_tay/leftLittleIntermediate: mọi mốc trượt; chỉ số mọi mốc cùng trượt: ["v_min", "lat"]; app trượt ["v_min", "lat"]
- nam_tay/leftLittleDistal: mọi mốc trượt; chỉ số mọi mốc cùng trượt: ["v_min"]; app trượt ["v_min"]
- nam_tay/leftThumbProximal: mọi mốc trượt; chỉ số mọi mốc cùng trượt: ["loi"]; app trượt ["v_max", "loi"]
- nam_tay/leftThumbDistal: mọi mốc trượt; chỉ số mọi mốc cùng trượt: []; app trượt ["v_min"]
- nam_tay/rightIndexProximal: mọi mốc trượt; chỉ số mọi mốc cùng trượt: ["lat"]; app trượt ["lat", "loi"]
- nam_tay/rightIndexIntermediate: mọi mốc trượt; chỉ số mọi mốc cùng trượt: []; app trượt ["v_min", "lat"]
- nam_tay/rightIndexDistal: mọi mốc trượt; chỉ số mọi mốc cùng trượt: []; app trượt ["v_min"]
- nam_tay/rightMiddleProximal: mọi mốc trượt; chỉ số mọi mốc cùng trượt: ["lat"]; app trượt ["v_min", "lat"]
- nam_tay/rightMiddleDistal: mọi mốc trượt; chỉ số mọi mốc cùng trượt: []; app trượt ["v_min"]
- nam_tay/rightRingProximal: mọi mốc trượt; chỉ số mọi mốc cùng trượt: ["lat"]; app trượt ["v_min", "lat", "loi"]
- nam_tay/rightRingIntermediate: mọi mốc trượt; chỉ số mọi mốc cùng trượt: []; app trượt ["v_min", "lat"]
- nam_tay/rightRingDistal: mọi mốc trượt; chỉ số mọi mốc cùng trượt: []; app trượt ["v_min"]
- nam_tay/rightLittleProximal: mọi mốc trượt; chỉ số mọi mốc cùng trượt: ["lat"]; app trượt ["v_min", "lat"]
- nam_tay/rightLittleIntermediate: mọi mốc trượt; chỉ số mọi mốc cùng trượt: ["v_min", "lat"]; app trượt ["v_min", "lat"]
- nam_tay/rightLittleDistal: mọi mốc trượt; chỉ số mọi mốc cùng trượt: ["v_min"]; app trượt ["v_min"]
- nam_tay/rightThumbProximal: mọi mốc trượt; chỉ số mọi mốc cùng trượt: ["loi"]; app trượt ["v_max", "loi"]
- nam_tay/rightThumbDistal: mọi mốc trượt; chỉ số mọi mốc cùng trượt: []; app trượt ["v_min"]

#### Ô mốc đạt mà app (dòng `APP`) trượt (2)

- co_ngua_40/neck: app trượt ["v_min"]; mốc đạt: B_DQS, B_GOC, C_A18, C_A18_DQS
- nam_tay/rightMiddleIntermediate: app trượt ["v_min", "lat"]; mốc đạt: C_A18

## Tư thế nghỉ (ma trận da = I), cùng thước + ngưỡng P từng tư thế

- APP: ô trượt ở nghỉ 0 []; |V−1| max 0.00e0; Σ đếm 0; |lồi/lõm| max 0.000 mm
- APP_E: ô trượt ở nghỉ 0 []; |V−1| max 0.00e0; Σ đếm 0; |lồi/lõm| max 0.000 mm
- A14: ô trượt ở nghỉ 0 []; |V−1| max 0.00e0; Σ đếm 0; |lồi/lõm| max 0.000 mm
- AV1: ô trượt ở nghỉ 0 []; |V−1| max 0.00e0; Σ đếm 0; |lồi/lõm| max 0.000 mm
- B (mọi dòng B): ô trượt ở nghỉ 0 []; |V−1| max 0.00e0; Σ đếm 0; |lồi/lõm| max 0.000 mm
- C_A18: ô trượt ở nghỉ 0 []; |V−1| max 0.00e0; Σ đếm 0; |lồi/lõm| max 0.000 mm
