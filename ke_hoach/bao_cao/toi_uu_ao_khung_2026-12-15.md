# Tối ưu áo đi theo người từng khung — 2026-12-15

Crate `xuong-vai`. Đường cũ (`AoChay`, `RongSong`, `OmSong`, `CungTheo`) GIỮ NGUYÊN, không đổi số. Đường nhanh là kiểu/hàm THÊM.

## Thiết kế đã chọn (độ phức tạp mỗi khung)

| Loại mảnh | Đường nhanh | CPU mỗi khung |
|---|---|---|
| Ôm | LBS bằng `manh.da` (GPU) | 0 |
| Cứng | `cung_xuong::da_cung`: mỗi MẢNH RỜI (liên thông tam giác + hàn đỉnh ≤ 1 cm) bám MỘT xương = xương trội ở dải tiếp xúc mảnh–thân (đỉnh có \|kc\| ≤ min + 1 cm, cộng trọng số da THÂN tại điểm gần nhất). Trả `Da` cứng (1 xương/đỉnh, w = 1) → cùng đường LBS GPU | 0 |
| Rộng (tắt) | như Ôm (`manh.da`) | 0 |
| Rộng (bật) | `BoRong` = `VatNang` + `RongNhanh`/mảnh | O(S + ô phủ) + XPBD + O(1)/truy vấn |

- `VatNang` (`src/vat_nang.rs`): dùng lại `xuong_va_cham::suy_luoi::suy_tu_luoi` (viên nang/cầu đã có cho tóc) trên thân nghỉ với ma trận ĐƠN VỊ → hình ở hệ lưới nghỉ; mỗi khung chỉ nhân ma trận DA (`hinh_ra_the_gioi`), rồi dựng lưới ô đều 4 cm (CSR, 2 lượt). Mỗi ô giữ hình có hộp bao nới 3 cm chạm ô ⇒ `kc(p)` đúng tuyệt đối khi kc thật < 3 cm (mọi ngưỡng bộ giải/đẩy ≤ 1 cm). Xương: trội của đỉnh thân trong hộp bao mảnh rộng nới 0,5 m (0,15 bỏ sót cẳng chân → xuyên 50 mm). Không thêm phụ thuộc.
- `RongNhanh` (`src/rong_nhanh.rs`) + `BuocNhanh` (`src/buoc_nhanh.rs`): cùng proxy XPBD/ghim/`DayDep` như đường cũ; không skin cả thân — chỉ LBS ~700–1400 đỉnh thân của tam giác ghim + vòng kề; pháp tuyến chỉ trên các tam giác đó (trùng bit `phap_tuyen` cả thân ở đỉnh ghim). Bước con 4 (cũ 12), kéo sau 8 (cũ 16).
- `GioiHanNhanh` (`src/gioi_han_nhanh.rs`): giới hạn giãn TRÙNG BIT `xuong_pbd::buoc_phu::gioi_han_gian` (test đơn vị), bỏ phép thử chắc chắn rỗng (bitset ứng viên; cạnh chỉ thử lại khi một đầu vừa dời). Chạy sau mỗi bước con (bộ giải với `gioi_han_gian = 0`), cộng Δx/dt vào vận tốc. Bước con 12: giải 57 → 33 ms.

## API công khai mới
- `xuong_vai::vat_nang::VatNang { pub bo: BoVaCham, .. }`: `moi(&ThanMac, vung: &[Vec3]) -> VatNang`, `tu_bo(BoVaCham)`, `cap_nhat(&mut self, mt: &[Mat4])`, `so_hinh()`, `hinh()`, `impl TruongKc`. Hằng `BIEN_LUOI`, `O_LUOI`, `BIEN_VUNG`.
- `xuong_vai::rong_nhanh::RongNhanh`: `moi(&Manh, &ThanMac, &VatNang) -> RongNhanh`, `buoc(&mut self, mt: &[Mat4], vat: &VatNang, dt: f32) -> &[Vec3]`, `dinh()`, `bo()`, `so_dinh_than_can()`, `pub loi`, `pub ms`. Hằng `BUOC_CON_NHANH = 4`, `KEO_SAU_NHANH = 8`.
- `xuong_vai::buoc_nhanh::BuocNhanh`: `chi_than_ghim(&mut self, &MoPhongRong, tam, n) -> Vec<u32>`, `buoc(&mut self, &mut BoMoPhongRong, than, tam, &dyn TruongKc, buoc_con, dt) -> Result<(), LoiBuoc>`.
- `xuong_vai::gioi_han_nhanh::GioiHanNhanh`: `dung(n, &[GoiKeo])`, `chay(&mut [Vec3], &[GoiKeo], g) -> u32`.
- `xuong_vai::cung_xuong`: `da_cung(&Manh, &ThanMac, &KcLuoi) -> (Da, Vec<u32>)`, `xuong_tiep_xuc(..) -> u32`, `manh_roi(&[Vec3], tam) -> (Vec<u32>, usize)`, hằng `DAI_TIEP_XUC`, `HAN_ROI`.
- `xuong_vai::ao_nhanh`: `enum CachDi { Da, Cung { da: Da, xuong: Vec<u32> } }`; `struct BoRong { pub vat, pub manh: Vec<(usize, RongNhanh)> }` + `BoRong::moi(&BoDo, &ThanMac)` (BLOCKING, `Send`); `struct AoNhanh { pub cach, pub mo_phong: Option<BoRong> }` + `moi`, `bat_mo_phong(BoRong)`, `tat_mo_phong() -> Option<BoRong>`, `buoc(&mut self, mt, dt) -> Vec<(usize, &[Vec3])>`.

```rust
// Lúc mặc (luồng chính, tức thì): bo ĐÃ qua mac_nghi_co_da
let mut ao = AoNhanh::moi(&bo, &than_nghi);            // Ôm/Rộng → CachDi::Da (manh.da); Cứng → CachDi::Cung{da,..}
for (i, c) in ao.cach.iter().enumerate() {              // nạp lên GPU: da của mảnh = manh.da hoặc da cứng
    let da = match c { CachDi::Da => bo.manh[i].da.as_ref(), CachDi::Cung { da, .. } => Some(da) };
}
// Bật mô phỏng mảnh Rộng ở luồng nền (dữ liệu sở hữu, không trạng thái toàn cục):
let (bo2, than2) = (bo.clone(), than_so_huu.clone());
let tay = std::thread::spawn(move || BoRong::moi(&bo2, &than2.mac()));   // 2,6–3,2 s
// ... khi xong: ao.bat_mo_phong(tay.join().unwrap());
// Mỗi khung: mt = ma trận da (app đã có cho GPU skinning)
for (i, dinh) in ao.buoc(&mt, DT) { /* ghi đè đỉnh mảnh i (mảnh rộng đang mô phỏng) */ }
// Tắt: let br = ao.tat_mo_phong();  (mảnh rộng quay về da GPU; bật lại = bat_mo_phong(br))
```

## ms/khung (release, 120 khung nghỉ→A→T, một luồng; bend của váy dùng nhóm luồng sẵn có của `BoGiai` khi ≥ 4096 ràng buộc)

| Bộ | Trước: TỔNG (Cứng / Rộng / thân+Kc) | Sau: TỔNG CPU (vật / rộng = giải + đẩy / cứng) | ≤ 8 ms? |
|---|---|---|---|
| vay_xanh_mu | ~2500 (2050 / 208 / 200) | 15,6 p95 22,9 (0,14 / 15,4 = 10,5 + 4,4 / 0,01) | KHÔNG |
| do_chien | ~112 (6 / – / 100) | 0,00 (Ôm + Cứng trên GPU) | ĐẠT |
| bo_cong_so | ~342 (98 / 44 / 200) | 5,2 p95 6,6 (0,13 / 5,1 = 4,7 + 0,4 / 0,02) | ĐẠT |

Khởi tạo `BoRong::moi` 2,6–3,2 s (cũ `RongSong::moi` 2,2–8,1 s) — chạy nền được.
Chỗ nghẽn còn lại của váy (2623 đỉnh proxy, 4146 đỉnh hiển thị): giải XPBD ~10,5 ms (4 bước con × [10 lượt kéo + uốn + 2 va chạm + giới hạn giãn ~4 ms]) + `DayDep` ~4,4 ms (lặp giới hạn giãn lưới hiển thị 64 vòng). Quét đã thử: bước con 2/3/6 → tổng 14,5/15,3/16,7 ms (ít bước con thì proxy kém → `DayDep` đắt lên). Muốn ≤ 8 ms cần: proxy thô hơn (≤ ~1300 đỉnh như công sở), hoặc tối ưu trùng-bit vòng giới hạn của `DayDep` (đường cũ, ngoài phạm vi), hoặc song song.

## Chất lượng Rộng — đường nhanh so đường cũ (cùng 120 khung, KcHop thân khung, ngoài vòng đo)

| Bộ | Nhanh: xuyên / max / giãn max / p99 | Cũ |
|---|---|---|
| vay_xanh_mu | 11 đỉnh / 5,9 mm / 4,6 % / 4,0 % | 0 / 0 / 4,5 % / 1,4 % |
| bo_cong_so | 0 / 0 / 4,0 % / 4,0 % | 0 / 0 / 0,6 % / 0,1 % |

Xuyên còn lại ở cẳng chân: viên nang báo +5,0 mm ngoài trong khi thân thật −5,9 mm (khe phủ của `suy_tu_luoi`, cho phép 8 % đỉnh ngoài 4,9 mm).

## Chất lượng đường app (6 tư thế `ba_bo`, Ôm = LBS `manh.da`, Cứng = da cứng theo mảnh rời, Rộng = đường nhanh 60 khung); max qua tư thế

| Bộ | Ôm (đỉnh/mm, giãn thô max, p99) | Rộng | Cứng | `ba_bo` hiện tại (cả bộ) |
|---|---|---|---|---|
| vay_xanh_mu | – | 57 / 31,6 mm, 28,0 % (4,5 %) [squat 45/31,6, ngồi 57/24,1] | 286 / 39,1 mm (giơ tay 160) | 214 / 34,7 mm, 30,5 % |
| do_chien | 56 / 25,6 mm, 145,9 % (54,2 %) [squat] | – | 30 / 25,7 mm | giãn 2604,8 % |
| bo_cong_so | 313 / 23,1 mm, 6813 % (105 %) [squat] | 146 / 8,2 mm, 1106 % (180 %) [squat] | 48 / 22,7 mm (squat) | 30 / 9,3 mm, 1784 % |

Giãn ở đây là giãn cạnh THÔ (l − l0)/l0 (Ôm/Cứng cạnh ≥ 1 mm), KHÁC thước "vượt thân" của `ba_bo` cho Ôm — chỉ so được thô. Nếp háng đồ chiến / giày ống ở squat: chỉ báo số, chưa sửa.
Cứng chọn xương: vay 'mao' 4 mảnh rời → [thigh.L, spine.003, spine.003, head]; do_chien 'material' → goc (×2), 'material_4' → thigh.R, 'equipment' → [foot.L, foot.R]; bo_cong_so giày → [shin.L, foot.R]. Xuyên Cứng chủ yếu: 'mao' trên spine.003 khi giơ tay (vai nâng vào), giày trái theo cẳng chân nên bàn chân gập ở squat xuyên đế, 'material' theo gốc không xoay theo hông.

## File
Mới: `src/vat_nang.rs` (199), `src/rong_nhanh.rs` (121), `src/buoc_nhanh.rs` (114), `src/gioi_han_nhanh.rs` (158), `src/cung_xuong.rs` (110), `src/ao_nhanh.rs` (95), `tests/do_ao_nhanh.rs` (171), `tests/do_ao_nhanh_6.rs` (125). Sửa: `src/lib.rs` (+6 dòng `pub mod`; sao lưu ở `ke_hoach/bao_cao/refactor_sao_luu_2026-12-14/toc_vai_toi_uu_khung/crates/xuong-vai/src/lib.rs`). Không sửa crate khác, không đổi đường cũ.
Log: `xuong/_thu/vai/do_ao_nhanh.log`, `do_ao_nhanh_6.log`, các lượt quét `xn*.log`.
Test đơn vị mới: `gioi_han_nhanh::thu::trung_bit_ban_goc`, `cung_xuong::thu::hai_manh_roi`, `ao_nhanh::thu::bo_rong_la_send`.

## Không đạt / chưa làm
- Váy `vay_xanh_mu` 15,6 ms > 8 ms (lý do ở trên). Không nới đích, không vá theo bộ.
- Bước con 4 thay 12 và kéo sau 8 thay 16 là đổi tham số chung của đường nhanh (đã đo: giãn max váy 4,6 % như cũ; p99 4,0 % vs 1,4 %).
- `AoChay` không đổi (đường chính xác cũ); chạy riêng từng loại mảnh làm qua `AoNhanh` (Cứng/Ôm qua `cach`, Rộng qua `mo_phong`).
- Chưa chạy cổng/`ba_bo` (lượt riêng).

## Lượt 4 (2026-12-16): mảnh Rộng `vay_xanh_mu` ≤ 8 ms?

Đo cuối (release, máy rảnh — chờ không còn cargo/rustc khác, `xuong/_thu/vai/do_ao_nhanh.log`), trung vị/p95:

| Bộ | Lượt 3 (người kiểm) | Lượt 4 tuần tự `buoc` | Lượt 4 song song `buoc_tre` (thời gian thực) |
|---|---|---|---|
| vay_xanh_mu | 14,5 / 21,0 | 12,5 / 20,6 (vật 0,14 + giải 7,8 + đẩy 5,2) | **8,8 / 11,7** — chưa đạt 8 |
| bo_cong_so | 5,0 | 4,1 / 5,3 (giải 3,7 + đẩy 0,4) | 3,9 / 4,9 |

Chất lượng (120 khung, KcHop thân khung): váy xuyên 13 đỉnh / 7,0 mm, giãn max/p99 4,6/4,1 % (lượt 3: 11 / 5,9 mm, 4,6/4,0 %;
đường cũ 0 / 0, 4,5/1,4 %); công sở 0 đỉnh, 4,1/4,1 % (lượt 3: 0, 4,0/4,0 %; cũ 0,6/0,1 %). Đầu vào bộ đồ đổi theo agent khác
(`mac_nghi`) nên số lệch nhỏ giữa các lượt không hoàn toàn do đường nhanh.

Đã làm:
- `GioiHanNhanh::chay_dung_sai` + `buoc_nhanh::DUNG_SAI_GIOI_HAN = 1e-3`: đo thấy giới hạn giãn bản gốc KHÔNG BAO GIỜ dừng sớm
  (luôn 64 cặp lượt/bước con, ~440 phép chiếu/lượt — cạnh vừa chiếu bị láng giềng đẩy vượt lại rất ít). Chỉ chiếu cạnh vượt
  giới hạn quá 0,1 % (vẫn chiếu về đúng giới hạn): váy 4,8 → 0,9 ms/khung, công sở 1,9 → 0,3. `chay` (dung sai 0) vẫn trùng bit bản gốc.
- `RongNhanh::buoc_tre` (song song, tất định): đẩy lưới hiển thị của khung f−1 ở luồng thứ hai (`std::thread::scope`, workspace
  không có rayon) trong lúc bộ giải chạy khung f. Dãy trả về trùng bit dãy `buoc` lùi một khung (test: 0 khung lệch / 120).
  Đổi lại: lưới hiển thị TRỄ 1 khung (16,7 ms) so với thân. `AoNhanh::buoc` (file agent khác) vẫn gọi `buoc` tuần tự.

Đã thử, KHÔNG giữ:
- Proxy thô (luật ngân sách đỉnh, `src/khoi_tao_nhanh.rs`, đã gỡ khỏi `lib.rs`, file còn lại chờ người dùng cho xoá): 1800 / 1300 /
  1000 đỉnh → giải 6,5 / 4,6 / 3,1 ms nhưng đẩy lưới hiển thị 43 / 42 / 53 ms, giãn 288 / 650 / 4514 % (lưới đẹp bám proxy thô hỏng,
  đúng như ghi chú cũ trong `proxy_han.rs`).
- Viên nang chặt hơn (`muc_bao` 0,99, `dung_sai_bao` 3 mm): 204 hình, đẩy 84 ms, công sở xấu đi. Khe cẳng chân còn nguyên.
- Ô lưới vật 2,5 cm / lề 1,5 cm: không nhanh hơn. Uốn một luồng thay nhóm luồng: như nhau.

Chỗ nghẽn còn lại: bộ giải Gauss–Seidel một luồng ~7,8 ms (4 bước con × [18 lượt kéo + uốn + 2 va chạm + giới hạn]); bản song
song bị chặn dưới bởi chính nó (+ ~0,9 ms tranh chấp). Muốn ≤ 8 ms cần giảm lượt kéo (kéo sau 4: giãn max 5,2 %) hoặc bộ giải
song song theo màu (đổi kết quả, ngoài phạm vi xuong-pbd).

## Lượt 6 (2026-12-16): khung vọt, `dat_lai`, váy lệch 84,5 cm

Đo: `tests/do_ao_nhanh_kb.rs` (MỚI, `#[ignore]`) gọi đúng `AoNhanh::buoc` như app, từng khung, 3 kịch bản; đi bộ là chuyển
động GIẢ (bộ sinh `di_bo` của app ở `xuong-dong-tac`, không phải phụ thuộc của `xuong-vai`; golden `vang/dong/di_bo_*.npz` là
khung xương thử 53 xương, không phải Antonia). Log `_thu/vai/kb_truoc.log` → `kb_sau.log`.

### Gốc khung vọt
- 160–200 ms = dựng lại gói ràng buộc HAI lần (gói kéo của `BuocNhanh` qua `xuong_pbd::goi::Goi` + gói trong `BoGiai`), mỗi lần
  ~78 ms, trong đó 76 ms là `neo_nhieu::dung_neo_nhieu` (neo tầm xa). Xảy ra ở (a) khung đầu (bộ giải mới tạo sau lắng) và
  (b) mọi khung THẢ GHIM (tập ghim cứng đổi).
- Thả ghim lại xảy ra quá nhiều vì phép "chìm" của `tha_ghim_lech` đo bằng viên nang (lồi ≤ 1 cm ra ngoài da) so với `cao`
  đo tới da thật → ghim sát da bị coi là chìm: váy thả 115/376 ghim, công sở 171/427 ghim NGAY LÚC LẮNG NGHỈ.
- Sửa: `goi_nhanh::goi_keo` (gói kéo tự tính, cùng thứ tự, không neo tầm xa, ~1–2 ms); giữ bộ giải + bộ đệm đã lắng; `cao_vat`
  (khe nghỉ tới CHÍNH collider) cho phép thả; thả ghim áp trễ `KHUNG_CHO_DUNG` = 6 khung, bộ giải mới dựng ở luồng nền
  (`goi_nhanh::dung_nen`, tất định).
- Còn lại: `DayDep` (đường cũ, không được sửa) — trượt 48 vòng, tới 12 000 truy vấn kc/khung ở squat công sở (~125 ms),
  15–22 ms khi đi bộ.

### Bảng ms/khung `AoNhanh::buoc` (p50 / tb / p95 / max, số khung > 8 ms) — trước → sau
| Bộ | đứng yên (60) | 6 tư thế (540) | đi bộ giả (120) |
|---|---|---|---|
| váy | 8,1/11,2/10,4/168, 30 → 11,5/10,9/14,2/17,2, 47 | 11,8/17,7/25,3/176, 450 → 11,9/14,4/24,8/27,8, 487 | 11,3/23,2/154/169, 120 → 16,4/16,7/20,0/22,3, 119 |
| công sở | 4,2/7,4/5,1/195, 1 → 3,5/3,5/3,5/3,5, 0 | 4,2/20,3/130/201, 136 → 4,1/19,8/134/153, 127 | 5,5/37,6/189/205, 30 → 16,3/16,3/20,2/25,5, 119 |
| đồ chiến | 0 | 0 | 0 |
Max vọt 168–205 → 17–28 ms (trừ squat công sở 153 ms do `DayDep`). p50 váy đứng yên/đi bộ tăng vì vải giờ giữ đủ ghim (không tụt)
nên `DayDep` làm việc thật; đích p95 ≤ 8 ms CHƯA đạt: nghẽn = `DayDep` (đường cũ) + bộ giải ~6–7 ms (váy).

### `dat_lai`
`AoNhanh::dat_lai(&mut self, mt: &[Mat4])` → mỗi mảnh rộng `RongNhanh::dat_lai(&mut self, mt, vat)`: trong MỘT lời gọi quét
nội bộ `QUET_DAT_LAI` = 12 bước từ ma trận bước trước sang `mt` + giữ `GIU_DAT_LAI` = 6 bước, xoá vận tốc sau mỗi bước, rồi đặt
lại vết khung trước của `DayDep` và đẩy lưới hiển thị một lần; khung sau gọi `buoc` như thường. Lớp đẩy Ôm không giữ trạng
thái nên không cần. Chi phí một lần ≈ 18 × bộ giải (~110 ms váy, ~50 ms công sở). Đã thử và bỏ: đặt thẳng proxy theo da (LBS):
gấu kẹt sai phía cẳng chân, rung 4–6 cm/khung mãi không lắng; thêm giới hạn giãn/đẩy khỏi thân ngay: vẫn vậy.
Test `tests/ao_nhanh_dat_lai.rs` (giả, không `#[ignore]`): sau `dat_lai` 40 % squat, lệch so với vải đi chậm 30 khung + giữ 60
là 0,5 cm (lệch LBS 21 cm là của chính LBS váy nón), 12 bước kế dời < 1 cm/khung; chân đung đưa 120 khung: lệch LBS ≤ 8,4 cm.

### Váy lệch 84,5 cm
- Gốc: lúc lắng nghỉ với 4 bước con, CỔ ÁO ĐỨNG của váy (cao hơn hàng ghim cổ 7 cm, cách thân 4–5 cm) lật sập 41–47 cm
  (333 đỉnh proxy > 10 cm; 12 bước con: 9,8 cm; đường cũ 5,6 cm) — uốn không đủ cứng với 4 bước con; cộng thả ghim sai lúc lắng.
- Sửa: giới hạn lệch lúc lắng (`R_MIN_DA` = 5 cm, `HE_SO_R_DA` = 0,2 × trắc địa tới ghim) → lắng nghỉ dời max 7,8 cm, 0 đỉnh > 10 cm.
- KHÔNG giữ được lúc chạy: khi tắt giới hạn sau lắng, cổ áo vẫn sập dần khi đứng yên (lệch LBS 50,5 cm ở đỉnh 3016). Bật lúc
  chạy với tâm LBS làm hỏng squat (giãn max váy/công sở 61/1566 % → 0,2: 1105/2203 %; 0,5: 392/2441 %; vùng < 30 cm: 812/1810 %)
  → tắt. Cần quyết: tăng bước con (12: ~2,5× ms) hoặc xử lý cổ áo/tay áo như phần cứng/vỏ đi theo. Lệch 80,7 cm ở 6 tư thế là
  tay áo lơ lửng (đỉnh cách thân 38,8 cm lúc nghỉ) — chỉ báo số.

### Chất lượng (sau)
- `do_ao_nhanh` 120 khung: váy xuyên 2 đỉnh / 2,1 mm, giãn 4,7/4,1 % (lượt 4: 13 / 7,0 mm, 4,6/4,1); công sở 0, 4,5/3,7 %;
  `buoc_tre` trùng bit `buoc` lùi 1 khung (đã thêm `assert_eq!`).
- `do_ao_nhanh_6` Rộng (max 6 tư thế): váy 89 đỉnh / 19,0 mm, giãn 61,5 % (p99 4,6); công sở 179 / 12,2 mm, 1566 % (p99 509).
  Lượt 3: váy 57 / 31,6 mm, 28 %; công sở 146 / 8,2 mm, 1106 %. Xấu hơn ở giãn max/p99 vì giữ đủ ghim (đúng như đường cũ) và
  thả ghim trễ 6 khung (thả ngay: váy 36 %, công sở 1407 % nhưng mỗi lần thả vọt ~80 ms).

### Hằng mới / file
Hằng: `goi_nhanh::KHUNG_CHO_DUNG` = 6; `rong_nhanh::{R_MIN_DA = 0,05, HE_SO_R_DA = 0,2, QUET_DAT_LAI = 12, GIU_DAT_LAI = 6}`.
File: MỚI `src/goi_nhanh.rs` (58), `tests/do_ao_nhanh_kb.rs` (116), `tests/ao_nhanh_dat_lai.rs` (100); SỬA `src/buoc_nhanh.rs`
(213), `src/rong_nhanh.rs` (242), `src/ao_nhanh.rs` (137, +`dat_lai`), `tests/do_ao_nhanh.rs` (190, +assert), `src/lib.rs` (+1).
Bỏ (mv `toc_vai_luot6_nhanh/da_bo/`): `da_proxy.rs`, `tests/tam_do_goi.rs`. Sao lưu: `toc_vai_luot6_nhanh/`.

## Lượt 7 (2026-12-16): bước đẩy lưới hiển thị `DayDep` trên đường nhanh

### Đo từng pha (`DayDep::dinh_nhanh` trả ms: thoát / khối / trượt / dự phòng)
Gốc: giới hạn giãn DỰ PHÒNG (`gioi_han`, chạy khi trượt còn giãn > 4,5 %, chỉ được chọn khi giãn ít hơn) — 4–17 ms khi
đi bộ, ~115–125 ms squat công sở (64 vòng × thoát chia đôi 12 truy vấn cho đỉnh vừa dời); trượt 2–10 ms (48 vòng, thử lại
mọi cạnh mỗi vòng); thoát/khối < 2 ms.

### Thuật toán (đường cũ `dinh_ghi`/`chay_goc`/`gioi_han` và `ba_bo` không đổi — chỉ thêm `#[path] mod` vào `day_dep.rs`,
`day_truot.rs`)
- `day_truot_nhanh.rs` `chay_goc_nhanh` (TRÙNG BIT): bước co cạnh chỉ thử cạnh có cụm vừa đổi t (bitset theo thứ tự cạnh +
  kề cụm → cạnh; cụm đổi do chiếu cũng đánh dấu).
- `day_dep_gioi_nhanh.rs` `gioi_han_nhanh` (TRÙNG BIT cùng số vòng): ứng viên cạnh + cận Lipschitz bỏ truy vấn kc chắc
  chắn ≥ khe (chỉ với trường 1-Lipschitz như `VatNang`, cờ `lip`).
- `day_dep_nhanh.rs` `dinh_nhanh`: dự phòng chạy SONG SONG với trượt (`std::thread::scope`, cùng đầu vào, tất định) và chỉ
  `VONG_DU_PHONG` = 8 vòng (64 → 16 → 8 → 0, xem hằng). Test trùng bit `tests/ao_nhanh_daydep.rs` (giả + thật squat, với
  `dinh_nhanh_vong(.., VONG_DEP)`).
- `AoNhanh::buoc_tre` (THÊM): như `buoc` nhưng mảnh Rộng song song trễ 1 khung (`RongNhanh::buoc_tre`).
- Đã thử, bỏ: trần giới hạn giãn proxy 16 lượt (váy 6 tư thế giãn 61,5 → 124,9 %); trượt 24/12 vòng (công sở xấu đi /
  váy giãn 5,3–6,1 %); `KHUNG_CHO_DUNG` 12 (váy 6 tư thế 180,9 %).

### Bảng `do_ao_nhanh_kb` (p50 / tb / p95 / max, > 8 ms) — lượt 6 → lượt 7 (lần 1; lần 2 lệch ≤ 0,5 ms p95)
| | váy | công sở |
|---|---|---|
| đứng yên `buoc` | 11,5/10,9/14,2/17,2, 47 → 7,9/8,3/10,1/11,1, 25 | 3,5/3,5/3,5/3,5, 0 → 3,7/3,7/3,8/3,9, 0 |
| đứng yên `buoc_tre` | – → 6,6/6,8/7,7/8,7, 3 | – → 2,9/2,9/3,0/3,0, 0 |
| 6 tư thế `buoc` | 11,9/14,4/24,8/27,8, 487 → 7,8/8,9/11,4/48,0, 228 | 4,1/19,8/134/153, 127 → 4,1/8,7/38,0/43,8, 116 |
| 6 tư thế `buoc_tre` | – → 6,6/7,7/9,4/55,4, 140 | – → 3,3/6,4/23,1/27,5, 114 |
| đi bộ `buoc` | 16,4/16,7/20,0/22,3, 119 → 8,5/9,4/10,7/46,7, 108 | 16,3/16,3/20,2/25,5, 119 → 5,4/5,6/7,4/18,1, 5 |
| đi bộ `buoc_tre` | – → 7,1/8,5/8,9/60,7, 35 | – → 3,5/4,1/5,7/26,6, 3 |
Đồ chiến 0. Max 45–60 ms = khung thay bộ giải sau thả ghim khi khung chạy liên tục (luồng dựng ~80 ms chưa xong sau 6 khung).
`dat_lai`: 121 ms váy, 65 ms công sở (18 bước). Đích p95 ≤ 8 ms: ĐẠT công sở đi bộ/đứng; váy đứng yên chỉ với `buoc_tre`;
CHƯA ĐẠT váy đi bộ/6 tư thế (8,9–11,4) và công sở 6 tư thế (squat/ngồi: giới hạn giãn proxy ~20 ms + dự phòng ~15 ms).

### Chất lượng (mốc lượt 6 → lượt 7)
`do_ao_nhanh`: váy 2 đỉnh / 2,1 mm, giãn 4,7/4,1 % → như cũ; công sở 0, 4,5/3,7 % → như cũ.
`do_ao_nhanh_6` Rộng: váy 89/19,0 mm/61,5 % (p99 4,6) → 88/19,0/61,5 (4,6); công sở 179/12,2 mm/1566 % (p99 509) →
179/13,2 mm/1521 % (p99 503) — xuyên max +1,0 mm do dự phòng 8 vòng (16 vòng: 183/12,2/1533).

### Hằng / file / test
Hằng: `day_dep::nhanh::VONG_DU_PHONG` = 8. File mới: `day_dep_nhanh.rs`, `day_dep_gioi_nhanh.rs`, `day_truot_nhanh.rs`,
`tests/ao_nhanh_daydep.rs`; sửa `day_dep.rs` (+5 dòng mod), `day_truot.rs` (+3), `rong_nhanh.rs`, `ao_nhanh.rs` (+`buoc_tre`),
`tests/do_ao_nhanh_kb.rs` (pha đẩy, chế độ song song, `dat_lai`). Sao lưu `toc_vai_luot7_daydep/`. Log `_thu/vai/kb7_*.log`,
`l7_cuoi.log`.
