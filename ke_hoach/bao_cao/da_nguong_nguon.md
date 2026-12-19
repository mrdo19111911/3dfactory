# DA: truy nguồn ngưỡng mức P + khả thi vật lý (CHỈ ĐỌC + ĐO, chưa đổi gì)

Ngày 2026-12-12. Test đo: `crates/xuong-do-da/tests/nguong_kha_thi.rs` (+ `nguong_kha_thi/{bang,dot_cung}.rs`, `#[ignore]`, release).
Chạy: `cargo test -p xuong-do-da --release --test nguong_kha_thi -- --ignored --nocapture --test-threads=1` (6 s).
Cấu hình đo (cùng một lần chạy, cùng thước cổng `chay_cong_k`, cổng P, k = 6):
- A = mặc định (`them_mac_dinh` #14+#18+#16) + xương ngón `GOC_GON`, LBS, KHÔNG hình sửa: **48/67** (dữ liệu "49/67" của người dùng là có hình sửa; chênh 1 ô). Chung: lệch T/P 2,609 mm (trượt), |V thân−1| 0,0105 (đạt).
- B = "đốt cứng": nhân vật gốc 54 xương, mỗi đỉnh đi CỨNG theo xương nặng nhất (không trộn, không xương phụ): 4/67.
- C = LBS thuần, không xương phụ: 18/67.
Lưới: 71 980 tam giác, 36 030 đỉnh.

## 1. Truy nguồn ngưỡng P

Kết luận chung: KHÔNG có ngưỡng P nào ở mục (a) "đo thật trên dữ liệu" theo nghĩa đặt ngưỡng từ phân bố đo. Cả bảng sinh ra một lần trong `ke_hoach/02_da.md` mục 5 "Bảng A" (dòng 110-128) do agent lập kế hoạch, cột P ghi "mức phim (đích cuối)". Cột "nền" cạnh nó là số đo thật của bản Python (`bao_cao/da_kiem_phu_python.md` mục 11, bảng ở mục 4 dòng 37-50), nhưng cột P KHÔNG có công thức nối với nền, không có bài báo, không có dữ liệu da người. Mã Rust chép nguyên: `crates/xuong-do-da/src/nguong/bang_p.rs:26-45` ("bảng A cột Cổng P"; dòng 37 "tạm: như dòng gần nhất"). Kiểm tra `DA-3.14` chỉ xác nhận Rust == bảng A (da.md:178, "108 ô P trùng tuyệt đối"), không xác nhận bảng A hợp lý. Bản Python `bo_xuong/do_da.py`, `tests/test_phu_*.py` không chứa ngưỡng cổng; chỉ có vài kiểm thử V (`test_phu_that.py:36,44,57`: V ≥ 0,92/0,89 khuỷu 120/135, V ≥ 0,95 ở 90°, V ≥ 0,94 vai 90) — đó là số thiết kế của Python, loại (c) có đệm (a). Câu hỏi Q10 (`CAU_HOI.md:27`): V thân 2 % "như bản Python đã đạt"; `02_da.md:229` ghi thẳng "(d) Ngưỡng thể tích toàn thân 2 % là ước lượng, chưa đo". `02_da.md:222` rủi ro (3): "Tự xuyên ở nếp gập sâu là da chạm da thật; ngưỡng P ở 140°/ngồi xổm có thể phải nới sau DA-1.8" — người lập bảng đã tự thấy.

Loại: a = đo thật trên dữ liệu, b = tài liệu/bài báo, c = đặt ước lượng không căn cứ đo, d = không tìm thấy nguồn. (Ghi "c*" = đặt ước lượng nhưng có suy ra được quy luật từ nền Python, tôi SUY RA từ tỉ lệ, không có tài liệu nào ghi.)

| ngưỡng P | giá trị | nhóm ô | nguồn (đường dẫn:dòng) | loại |
|---|---|---|---|---|
| V ± | 3 % (khuỷu 45/70, vai 90, cổ ×3, cổ nghiêng/vặn thân tạm) / 5 % (khuỷu 90–140, gối, háng, vai 150, ngồi xổm) | mọi ô thân/chi | bang_p.rs:28-45; 02_da.md:116-127 | c (không công thức; nền cổ ngửa 0,96 và khuỷu 70 0,966 đã dưới chính cận 0,97) |
| lật | 0/0/5/5/10 (khuỷu 45…140, tăng theo góc), gối 120 ≤ 5, háng 90 ≤ 20, ngồi xổm ≤ 20, nắm tay 0, cổ 0 | khuỷu, gối, háng, nắm | bang_p.rs:28-34,36-38,41; 02_da.md:116-126 | c* (háng: nền 51 → 20 ≈ 0,4×) |
| xuyên | 0/0/5/10/20 theo góc khuỷu; háng 90 ≤ 30; ngồi xổm ≤ 30; cổ 0 | khuỷu, háng, ngồi xổm, cổ | như trên | c* (háng: nền 89 → 30 ≈ nền/3; ngồi xổm "~ háng 90° nới nhất", bang_p.rs:37) |
| nếp | 0/1/5/10 (khuỷu) | khuỷu 45–120 | bang_p.rs:28-31 | c |
| giãn>2 | gối 120 ≤ 15, vai 90 ≤ 10 | gối, vai 90 | bang_p.rs:33,35 | c* (gối: nền 36 → 15; vai 90: nền 10 → 10 tức = nền) |
| bẹp<0,5 | gối 120 ≤ 40; háng 90 ≤ 60; ngồi xổm ≤ 60; vai 150 ≤ 37; cổ ≤ 12 | gối, háng, ngồi xổm, vai 150, cổ | bang_p.rs:33,34,36,37,39 | c* (gối: nền 87 → 40; háng 96 → 60; vai 112 → 37 = nền/3; cổ 12 = nền "(cũ)" SOI_DA 12 chép nguyên, nên ô cổ = nền) |
| cạnh max | ≤ 3,0 | vai 150 | bang_p.rs:36; 02_da.md:125 | c (nền 4,79; nền chia đòn không nêu) |
| cạnh min | ≥ 0,43 | vai 150 | như trên | d (không thấy số nền hay lý do nào ra 0,43; chỉ xuất hiện ở bảng A và da.md:406-407) |
| lồi (mm, nhân tỉ lệ cỡ người) | 1/2/4/8/10 theo góc khuỷu; nắm tay 2 | khuỷu, nắm tay | bang_p.rs:28-32,42 | c* (khuỷu: 1,0/2,0/4,0/8,0/10,0 ≈ nền +1,1/+1,7/+4,9/+5,2/+5,2 làm tròn lên) |
| lõm (mm) | ≥ −3 | khuỷu 90 | bang_p.rs:30 | c |
| r (bán kính nhỏ nhất) | ≥ 0,95 | khuỷu 140, vặn cẳng tay | bang_p.rs:32,38 | c (nền "(cũ)" 0,95) |
| nắm tay: V ∈ [0,93;1,05], lồi ≤ 2, lật 0 | | 30 ô nắm tay | bang_p.rs:40-41; 02_da.md:127 "tạm" | d: bảng A ghi "chưa đo → DA-3.14 ghi nền" rồi đặt tạm; Python không có ngón (không có nền) |
| V thân toàn cục | ≤ 2 % | mọi tư thế | nguong.rs; CAU_HOI.md:27; 02_da.md:229 | c ("ước lượng, chưa đo") |
| lệch T/P | ≤ 0,05 mm | tư thế đối xứng | nguong.rs; 02_da.md:128 | c (lưu ý: nền Python 2,56/4,30 mm; đạt được 0,048 mm chỉ khi soi gương) |
| w cắt k ≤ 5 %, lệch cắt ≤ 1 mm | | toàn cục | nen_o.rs:155-157; da.md:186 | a/người dùng quyết (w cắt: nới 3→5 % sau khi đo 3,94 %); 1 mm: c |

Quy luật suy ra (c*): ở ô có nền lớn, P ≈ nền/3 đến nền × 0,63; ở ô nền = 0 thì P tăng dần theo góc (0,0,5,10,20) như đường cong tay đặt. Không tài liệu nào giải thích "vì sao 20/30/60" thay vì 40/90/100.

Sát mép với chính nền Python (đọc bảng A; số từ `bang_nen.rs`): cổ ngửa V 0,96 < 0,97; khuỷu 70 V 0,966 < 0,97; vai 90 V 0,954 < 0,97; khuỷu 120 V 0,928, khuỷu 140 0,885, vai 150 0,870 đều < 0,95. Tức "đích" đặt trên cả bản Python tốt nhất.

## 2. Khả thi vật lý bằng số

### 2.1 Số tam giác trong vùng ô trượt (cổng, da gốc) và tỉ lệ

| ô | tam giác vùng | đo A / ngưỡng P | tỉ lệ A | ngưỡng tính theo % vùng |
|---|---|---|---|---|
| háng 90 đùi T/P | 2 209 | lật 47–49 / 20; xuyên 83–91 / 30 (cặp); bẹp 97–102 / 60 | lật 2,2 % ; bẹp 4,4–4,6 % | 20 → 0,9 % ; 60 → 2,7 % |
| ngồi xổm đùi T/P | 2 209 | lật 105–108 / 20; xuyên 227–231 / 30; bẹp 129–134 / 60 | lật 4,8 % ; bẹp 5,8–6,1 % | như trên |
| vai 150 cánh tay T/P | 2 208 | bẹp 66 (T), 55 (P) / 37; cạnh max 4,19 (T) / 3,0; cạnh min 0,30–0,31 / 0,43; V 0,970 (T), 1,001 (P) đạt | bẹp 3,0 / 2,5 % | 37 → 1,7 % |
| nắm tay .01 index/middle/ring/pinky | 4 249 / 4 551 / 4 093 / 3 191 (vùng gồm cả lòng bàn tay) | lật 6 (T), 10 (P) / 0 | 0,14–0,24 % | 0 tuyệt đối trên 4 000+ tam giác |
| thumb.01 / thumb.02 | 1 248 / 1 114 | V 0,900 / 1,49 ; lật 0–1 | — | — |
| khuỷu (đối chiếu) | 805 | lật/xuyên 0 | — | "0 tam giác lật trong 805" |
| cổ (đối chiếu) | 19 209 neck / 32 276 head | bẹp ≤ 12 | 0,06 % | rất rộng: 12 trên 19 209 |

Nhận xét đếm tuyệt đối: ngưỡng KHÔNG chuẩn hoá theo số tam giác vùng. Ô cổ cho 12/19 209 = 0,06 % nhưng ô đùi cho 60/2 209 = 2,7 % và vai 37/2 208 = 1,7 %; ô nắm tay đòi 0 lật trên ~4 000 tam giác. Cùng một tiêu chí "bẹp ≤ N" nhưng N/tam giác lệch 40 lần giữa các nhóm. Đổi mật độ lưới (tăng gấp đôi) thì cùng một nếp gấp đếm gấp đôi. Xuyên là số CẶP tam giác (không phải tam giác), nên không có mẫu số tự nhiên.

### 2.2 Mốc "đốt cứng" (B) và C (LBS thuần) — cùng lần chạy

Cảnh báo cách đọc: B có "rách" ở mép đốt (cạnh max 18–51×, giãn2 85), nên lật/xuyên của B gồm cả vết rách; B KHÔNG phải cận dưới thật cho lật/xuyên. B chỉ cho: (i) bẹp do trộn = 0 khi không trộn; (ii) thể tích khi da không nở ra.

| ô | A (mặc định+GOC_GON) | B (đốt cứng) | C (LBS thuần) | P |
|---|---|---|---|---|
| háng 90 đùi T: V · lật · xuyên · bẹp | 1,001 · 47 · 91 · 97 | 1,036 · 47 · 209 · 0 | 0,810 · 123 · 130 · 179 | V 0,95–1,05 · ≤20 · ≤30 · ≤60 |
| ngồi xổm đùi T | 1,001 · 105 · 227 · 129 | 1,022 · 47 · 214 · 0 | 0,679 · 189 · 156 · 226 | cùng |
| vai 150 T: V · bẹp · cạnh min/max | 0,970 · 66 · 0,30/4,19 | 0,951 · 18 · 0,34/22,9 | 0,786 · 124 · 0,12/6,02 | V ≥ 0,95 · ≤37 · ≥0,43 / ≤3,0 |
| vai 150 P | 1,001 · 55 · 0,31/2,61 | 1,003 · 15 · 0,17/18,7 | 0,741 · 117 · 0,12/4,54 | |
| index.01 T: V · lật · lồi | 1,036 · 6 · 12,7 | 1,054 · 270 · 0 | 0,979 · 70 · 13,3 | V 0,93–1,05 · 0 · ≤2 |
| middle.01 T | 0,834 · 6 · 1,3 | 0,886 · 294 · 0 | 0,812 · 70 · 0 | |
| ring.01 T | 0,888 · 6 · 3,2 | 0,819 · 288 · 4,7 | 0,707 · 70 · 3,2 | |
| pinky.01 T | 0,880 · 6 · 2,9 | 0,895 · 218 · 0 | 0,766 · 59 · 0 | |
| thumb.01 T | 0,900 · 0 · 0 | 0,983 · 33 · 0 | 0,940 · 0 · 0 (ĐẠT) | |
| thumb.02 T | 1,49 · 0 · 8,4 | 1,243 · 35 · 0 | 1,200 · 0 · 7,3 | V ≤ 1,05 · lồi ≤ 2 |

Tại sao đáng tin điều gì:
- Háng 90 / ngồi xổm: đốt cứng, không còn bẹp nào do trộn (0), vẫn lật 47 và xuyên 209–214: số lật/xuyên ở nếp bẹn không đến từ "trộn xương" mà từ việc hai khối (đùi, bụng) gập lên nhau. (Chú ý rách mép đóng góp một phần; xem SO_SANH_HINH_SUA.md mục 8: đùi–bụng chồng 191 đỉnh / 530 tam giác / 2,2 % V0 ở háng 90, 307/828/5,0 % ở ngồi xổm, đo bằng chồng cứng hai phần.) Cận dưới bẹp ngồi xổm khi giữ bán kính và không xuyên: **≥ ~101–102** (SO_SANH_HINH_SUA.md §8, ước lượng lý thuyết). ĐÃ CHẠY LẠI `nep_chan` cùng phiên (562 s do cargo tranh khoá): ngồi xổm đùi T/P, khi uốn cho xuyên 227/231 → 0 và lật 105/108 → 1–3, thì bẹp tăng 129/134 → 143/162 (mức 1), 123/150 (mức 0,75); mức 0,5: lật 11–13, xuyên 38/32, bẹp 122/138. Tức xuyên ≤ 30 đạt được kèm bẹp ≥ ~122, không bao giờ ≤ 60 (đo thật, thay cho ước 101). Đồng thời cẳng chân V 0,957 → 0,91–0,93 (tệ đi). Háng 90: ω = 0 (bẹp không bắt buộc); `nep75` đạt lật 0/xuyên 0/bẹp 45 nhưng làm V thân 0,0252 (> 0,02).
- Gốc ngón: A và C đều có V ≤ 0,89 ở middle/ring/pinky; đốt cứng cũng 0,82–0,90. Muốn V ≥ 0,93 ở ring/middle phải thêm thể tích (xương phụ/đẩy K) → lồi vượt 2 mm (SO_SANH_PHU.md "Vòng 2" dòng 876-898: trần K 0,25 cho middle V 0,902 · pinky V 0,937 nhưng lồi 3,65; ép K 0,2 pinky V 0,93 lồi 2,9). Đốt cứng ring lồi 4,7 tại ĐÚNG ô (cùng số SO_SANH_PHU.md:873) — là do đỉnh ngón út trong bán kính 20 mm quanh tâm khớp nhẫn, không do da sai.
- thumb.02: V 1,49 trong A nhưng 1,20 ở C và 1,24 ở B: "V ≤ 1,05" không thể đạt ở nắm tay vì vùng đo là đoạn −0,4…0,4 L quanh khớp, mà ngón cái cuộn vào lòng bàn tay bị kéo vào vùng (V đếm cả phần da kẽ cái–trỏ). Ngay đốt cứng cũng 1,24.

### 2.3 Cặp ngưỡng mâu thuẫn trong cùng ô (đạt cái này thì trượt cái kia)

1. **Ngồi xổm đùi: xuyên ≤ 30 ⇔ bẹp ≤ 60.** Không xuyên + giữ bán kính ⇒ bẹp ≥ ~101 (cận dưới nep_chan). Đạt bẹp ≤ 60 chỉ khi cho da chồng (xuyên ≥ ~200 như A/B). Hai ngưỡng loại trừ nhau trong tư thế này, trừ khi cho phồng ra (luật lồi cấm).
2. **Háng 90 đùi: xuyên/lật ≤ 20,30 ⇒ V thân.** `nep75` đạt ô nhưng V thân 0,0252 > 0,02 (SO_SANH_HINH_SUA §8 bảng nep_cong). Ô đạt ⇒ toàn cục trượt.
3. **Gốc ngón giữa/nhẫn/út: V ≥ 0,93 ⇔ lồi ≤ 2 mm.** Cận số: middle V 0,886 đốt cứng; 0,902 cần trần K 0,25; ring/pinky: V 0,93 ⇒ lồi 2,9 (SO_SANH_PHU.md:881-883, 893-897). Không điểm nào đạt cả hai.
4. **vai 150: cạnh max ≤ 3,0 ∧ cạnh min ≥ 0,43 ∧ bẹp ≤ 37 ∧ V ≥ 0,95.** Cạnh min/max là cực trị của một cạnh duy nhất trong 2 208 tam giác (≈ 6 600 cạnh): dải [0,43; 3,0] có tỉ số 7×. A: 0,30/4,19 (T) và 0,31/2,61 (P), nền Python max 4,79. Gần như không thể "đồng thời" mà không chọn lọc đỉnh nách. Ghi chú: ở họ tư thế nhịp vai (`vai_nhip_nv`, KHÁC tư thế cổng nên chỉ tham khảo xu hướng, test `quet_vai`): bẹp 7 (90°) → 20 (110°) → ~36 (130°) → 44–48 (140°) → 61–63 (150°): ngưỡng 37 đã bị chạm ở ~130°; cạnh min 0,37–0,38 đã < 0,43 ở 90°, 0,16 ở 110°. Tức ngay ở tầm vai thấp (90°) cạnh min 0,43 đã không giữ được ở họ tư thế này.
5. **thumb.02: V ≤ 1,05 ∧ lồi ≤ 2** : xem 2.2, V 1,2–1,5 ở mọi cách gắn đã thử.
6. **Cổ ngửa: V ∈ [0,97;1,03]** bị trượt ở A VÀ C (0,960 = nền Python 0,96): ngưỡng chặt hơn chính bản Python tốt nhất, không liên quan bẹp/lật. Còn "sát mép" ở A: cổ cúi V 1,023 (max 1,03), bẹp cổ cúi 12/12 (đúng mép), khuỷu 70 lồi 2,0/2,0, vai 90 T giãn2 10/10, ngồi xổm cẳng chân xuyên 27/30 và V 0,957/0,95, cổ xoay bẹp 10/12 (test `sat_mep_o_dat`).

### 2.4 Ngưỡng sát mép ngay ở gập nhẹ
Ô đạt ở A mà chỉ cách mép: khuỷu 70° (gập nhẹ) lồi 2,00 / 2,0; cổ cúi bẹp 12/12; cổ cúi V 1,023/1,03; cổ ngửa đầu V 0,971/0,97. Ngoài ra V ô cổ ngửa thân trượt. Không có ô đếm xuyên/lật nào ở góc ≤ 90° bị sát mép (0/0).

## 3. Thực tế ngoài đời (ước lượng tài liệu giải phẫu/đồ hoạ, KHÔNG phải số đo của tôi)

- Nếp bẹn khi ngồi xổm/hông gập 120°+: đùi và bụng dưới thật sự ép vào nhau; da và mỡ bị nén tại nếp, da chạm da. Đồ hoạ chuyên nghiệp cho phép phần mềm "chạm/nén" (soft contact, nhân vật phim có xương phụ/PSD/corrective shape) chứ không giữ thể tích mỗi tam giác. Ngưỡng "xuyên 0" cho da không có va chạm là vô nghĩa ở nếp sâu: LBS không biết có mảng da kia, nên "xuyên" thực chất đo độ sâu nếp chứ không đo lỗi. Số cặp xuyên theo khoảng nghỉ: 49 cặp < 3 cm, 40 cặp 3–10 cm ở háng 90 (nep_chan, trích SO_SANH_HINH_SUA §8): phần lớn là nếp bẹn tự gập chồng chính nó.
- Kẽ ngón khi nắm: da giữa các ngón dồn lại thành nếp, hai ngón ép nhau nên V đoạn gốc ngón giữa/nhẫn giảm (da/mỡ bị nén sang bên); thể tích đoạn đo ≥ 0,93 gần như bắt thể tích ngón KHÔNG giảm, trái với thực tế nén mô mềm nhẹ ở gốc ngón khi nắm chặt. Con số 7 % nén không có tài liệu tôi dẫn được; coi là chưa biết.
- Nách khi giơ tay 150°: da nách dồn nếp, mặt trong cánh tay và thân áp nhau; lồi ≤ 2 mm tới tâm khớp, cạnh min ≥ 0,43 là tiêu chí chống kẹo/ép tuyệt đối nhưng ở nách thật, mô nén cạnh về 0,3 là bình thường (nếp da).

Chỉ số thực sự bắt lỗi NHÌN THẤY: V (sụp thể tích kiểu kẹo/bị phồng), r (thắt bán kính), lật (mặt trong lộ ra ngoài, nhìn là lỗ/chớp mặt), lồi (gồ), cạnh max (kéo giãn gai/gai mặt), nắm tay lật (da lòng bàn tay đảo mặt). Chỉ số phạt hiện tượng tự nhiên ở nếp sâu: xuyên (cặp tam giác cắt nhau ở nếp bẹn/nách/kẽ ngón), bẹp trong nếp (da nén 2× trở lên tại đáy nếp), lật nằm TRONG đáy nếp (mặt gấp đôi chính nó), cạnh min trong nếp; và đếm tuyệt đối thì phụ thuộc mật độ lưới.

## 4. Đề xuất sơ bộ (CHƯA ÁP) — cột "mốc tham chiếu" để trống cho agent khác

| ngưỡng nghi không hợp thực tế | nhóm ô | hướng sửa | căn cứ số | mốc tham chiếu |
|---|---|---|---|---|
| bẹp ≤ 60, xuyên ≤ 30, lật ≤ 20 (số đếm tuyệt đối) | háng 90, ngồi xổm đùi | (1) đổi sang tỉ lệ % tam giác của vùng, hoặc (2) loại phần "nếp bẹn" (đáy dải chuyển tiếp mặt trong) khỏi đếm xuyên/lật/bẹp và thêm đo riêng "độ sâu chồng (mm) tối đa" ; ngồi xổm: nới bẹp ≥ 130–140 (cận dưới ~101 khi xuyên 0, A đo 129–134 = 5,8–6,1 %), hoặc tách "ngồi xổm" khỏi bẹp | cận dưới bẹp ≥ ~101 > 60 (nep_chan); A 129/134; đốt cứng bẹp 0 nhưng xuyên 214; số cặp < 3 cm 49–53 | |
| xuyên ≤ 30 ở ngồi xổm khi không xuyên đòi bẹp ≥ 101 | ngồi xổm đùi | bỏ cặp ngưỡng loại trừ: giữ MỘT trong hai (xuyên theo độ sâu mm ≤ 5–8 mm tâm khớp, hoặc bẹp theo tỉ lệ) | 2.3 mục 1 | |
| V gốc ngón ≥ 0,93 cùng lồi ≤ 2 mm | middle.01, ring.01, pinky.01 (6 ô) | hạ V min xuống 0,88–0,90 (nền thực đo: đốt cứng 0,82–0,90; A 0,83–0,89; trần K 0,25 mới 0,902) HOẶC nới lồi 3 mm; không giữ cả hai | đốt cứng ring lồi 4,7, middle V 0,886; ép K ring V 0,93 ⇒ lồi 2,9 | |
| lật 0 trên ~4 000 tam giác ở gốc ngón | index/middle/ring/pinky .01 (8 ô) | đổi "lật 0" thành tỉ lệ ≤ 0,1 % tam giác vùng (≤ 4) hoặc bỏ lật ở kẽ cái–trỏ (lật 6/10 hiện ở kẽ cái–trỏ do ngón cái) | A: 6/10 trên 4 249 = 0,14–0,24 %; "chỉ 4 ngón" lật 0 (SO_SANH_PHU:871) | |
| thumb.02 V ≤ 1,05 và lồi ≤ 2 | thumb.02 T/P | đo V theo đoạn xương (không gồm da kẽ cái–trỏ) hoặc nới V max 1,25; lồi nới 8 | V 1,2–1,5 ở mọi cách gắn (A 1,49, B 1,24, C 1,20) | |
| cạnh min ≥ 0,43 và cạnh max ≤ 3,0 (một cạnh duy nhất) | vai 150 T/P | thay cực trị đơn bằng phân vị (vd 99,5 % cạnh trong [0,3; 4]) | A 0,30/4,19; không nguồn 0,43; 1 cạnh/6 600 | |
| bẹp ≤ 37 | vai 150 | đổi sang tỉ lệ (≤ 3 % vùng ≈ 66) | A 66/55; nhịp vai chạm 37 ở ~130° | |
| V ∈ [0,97;1,03] ô cổ ngửa, khuỷu 70, vai 90 | cổ ngửa, khuỷu 70, vai 90 | khớp với nền Python: V ≥ 0,95 | nền 0,96 / 0,966 / 0,954 < 0,97 | |
| V thân ≤ 2 % | toàn cục | giữ nhưng ghi "ước lượng" | `02_da.md:229` | |
| lệch T/P ≤ 0,05 mm | toàn cục | giữ cho model đối xứng; ghi rõ cần lưới/trọng số đối xứng nguồn | A 2,609 mm (nguồn lưới nách không đối xứng); B 0,048 | |

Ghi chú: phần lớn ô trượt (18) là do ngưỡng đặt không có căn cứ + vật lý (nếp sâu, V vs lồi), không phải "da kém". Mốc tham chiếu (Python/rig gốc) để agent khác điền.

## 5. Việc chưa làm / giới hạn
- `nep_chan` chạy xong sau 562 s (cargo tranh khoá); không cùng giây với `nguong_kha_thi` nhưng cùng mã, A đùi 129/134 trùng.
- Hình sửa bật (ra 49/67) không tái lập ở test này; A = 48/67 là cùng thước nhưng KHÔNG hình sửa.
- Sweep góc háng/gối chưa làm (tư thế `hang(...)` chỉ có ở một góc trong `tu_the_chuan/dat.rs`, không công khai API góc tuỳ ý); sweep góc chỉ làm cho vai (họ `vai_nhip`, khác tư thế cổng).
- Đốt cứng B (xương nặng nhất, không xương phụ) KHÔNG phải cận dưới của lật/xuyên (có rách mép); chỉ dùng cho V và bẹp-không-trộn.
