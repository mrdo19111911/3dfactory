# Khảo sát kho tóc trong `quan_ao/` (2026-12-10)

Chỉ đọc. Không ghi, xoá hay tạo file nào trong `quan_ao/`, `models/`, `nguoi3d/`. Script nháp nằm ở `C:\Users\Ryzen\AppData\Local\Temp\claude\s\279084766631\scratchpad\khao_sat_toc\` (xem mục e).

## (a) Tóm tắt

1. **Kho `quan_ao/` không có file tóc nào.** Thư mục có 29 GLB ở cấp 1 và 7 GLB ở `_bo_di/` (thư mục đã bỏ, không dùng). Cả 29 GLB cấp 1 đều là quần áo, giày hoặc phụ kiện. Theo `_SPEC.md`, tiêu chí 2 là "không lẫn da/tóc/mặt", và tóc đã bị bỏ có chủ ý lúc tách đồ.
2. Tài liệu kho ghi **0 file tóc đã xuất**. Có hai loại nguồn tóc được nhắc tới:
   - (i) Lưới tóc nằm trong GLB nhân vật gốc: `_ket_qua/*.json`, mục `manh_tat_ca`, ghi 18 nguồn, trong đó **17 nguồn có lưới tóc** (xem bảng c).
   - (ii) Hai GLB "chỉ có tóc" được ghi ở `_phan_loai.md` dòng 60 là `voluminous_long_ponytail…` và `white_hair…`. Cả hai nằm ở `models/`, không nằm trong `quan_ao/`.
3. Tình trạng trên máy:
   - Hai GLB chỉ có tóc đều **có** (`models/`).
   - Nguồn nhân vật: đường dẫn ghi trong json là `D:/Downloads/...` hoặc `C:/Users/Tyzen/...` và **đều không còn**. Sáu nguồn có thật khi đổi sang đường dẫn mới bằng `duong_cu`. Chín nguồn có bản trùng tên ở `models/AppReady/_goc` hoặc `models/Origin Obj`, theo `nguoi3d/vi_du/_thong_ke_ds.py`.
4. **Dùng được ngay: 2 file.** Đó là hai GLB tóc của tác giả zHairezt, giấy phép **CC-BY-4.0**, ghi trong `asset.extras`. Cả hai không nằm trong danh sách loại.
5. **Một mảnh trong kho có tên giống tóc nhưng không phải tóc.** Trong `quan_ao/evita__giap_ao_choang.glb`, mảnh `Object_18` có tên vật liệu chứa "Evita_Hair_High". Thực ra đó là pha lê áo choàng (`PiFengShuiJing`): vật liệu OPAQUE, nằm ở y = 1,08–1,74 m, 12 thành phần. Không dùng mảnh này làm tóc.

## (b) Bảng từng file tóc

Các file đã đo bằng script thuần Python, đọc header, chunk JSON và BIN (`do_toc.py`).

| Mục | ponytail | white_hair |
|---|---|---|
| Đường dẫn | `D:\single-person-v4\models\voluminous_long_ponytail_with_bones.glb` (có bản trùng y hệt cỡ byte: `… (1).glb`) | `D:\single-person-v4\models\white_hair_arraged_to_one_side_with_bones.glb` |
| Nguồn gốc | Sketchfab, "Voluminous Long Ponytail (With Bones)", tác giả zHairezt; https://sketchfab.com/3d-models/voluminous-long-ponytail-with-bones-026293212cd8408a929f6533ed39b5c9 ; CC-BY-4.0 | Sketchfab, "White Hair Arraged To One Side (With Bones)", tác giả zHairezt; https://sketchfab.com/3d-models/white-hair-arraged-to-one-side-with-bones-82a7a474887045e8bea75528aea5555b ; CC-BY-4.0 |
| Tồn tại | có | có |
| Dùng được | **DÙNG ĐƯỢC**: nguồn rõ, CC-BY (phải ghi công tác giả), không thuộc danh sách loại | **DÙNG ĐƯỢC**: như bên cạnh |
| Dung lượng | 1,53 MB | 0,84 MB |
| Đỉnh | 21 273 | 7 649 |
| Tam giác | 23 174 | 9 896 |
| Số mesh/primitive | 20/20 (38 node) | 3/3 (26 node) |
| Dạng | **Thẻ tóc** (card): alpha BLEND, 2 mặt, nhiều dải hở. Tỉ lệ cạnh biên 0,16–0,44 ở các phần chính (một khối kín lẽ ra ≈ 0). Gồm phần đầu (Head01–03, part1/3) và đuôi ngựa (Ponytail01–011). Có 2 primitive rác chỉ 1 quad (Ponytail08/09 ở `Ponytail_mesh`, mỗi cái 2 tam giác) | **Thẻ tóc**: alpha BLEND, 2 mặt, tỉ lệ biên 0,21–0,32 |
| UV / pháp tuyến | có TEXCOORD_0 và NORMAL ở mọi primitive | có / có, thêm normalTexture |
| Ảnh | 1 PNG 512×1024 (97 KB), dùng chung | 3 PNG: 512×512 (171 KB, baseColor) và 2 ảnh 128×128 (12 KB, 14 KB) |
| Alpha | BLEND, doubleSided, cùng `KHR_materials_specular` | BLEND, doubleSided, `KHR_materials_specular` |
| Skin | 1 skin, 9 khớp. Phần đầu gắn 100 % vào khớp `"<tên hỏng>_00"`: tên khớp đầu bị lỗi mã hoá ngay trong file (ký tự U+FFFD). Đuôi ngựa phân trọng lượng lên chuỗi `Hair.001_01`…`Hair.006_06` | 1 skin, 18 khớp. Gắn vào `headUpper_02`, `hairAll_01`, `foreHead_03`, `head_00`, `joint1_05` và các chuỗi vật lý `hair01/02/03_physics_*` |
| Hộp bao, toạ độ thô của lưới (accessor) | x −0,094…0,095; y 0,884…1,469; z −0,189…0,087 | x −0,224…0,172; y −0,474…0,246; z −0,217…0,175 |
| Hộp bao sau ma trận cảnh | Rộng ×4,648: z −6,83…−4,11, xem mục d | Co ×0,01: cỡ 4–7 mm, xem mục d |
| Số thành phần liên thông (hàn đỉnh, dung sai 1e-6 × đường chéo hộp bao) | 231 tổng (Head02: 56, Head03: 49, part3mtl: 42, Head01: 23…) | 69 (14 + 37 + 18) |

Bảng phụ, kiểm trong kho: `quan_ao/evita__giap_ao_choang.glb`, mảnh `Object_18`. Mảnh có 785 đỉnh, 1 236 tam giác, OPAQUE, 12 thành phần, tỉ lệ biên 0,002, nằm ở y 1,08–1,74 m. Đây là **phụ kiện áo choàng, không phải tóc**.

## (c) Tóc nằm trong GLB nhân vật gốc

Các lưới này không phải file trong kho. **Chưa đo hình học.** Phạm vi việc được giao là file tóc trong kho, và kho không có file nào. Số tam giác lấy từ `_ket_qua/*.json`; mục "tồn tại" là kết quả kiểm `os.path.exists`.

| Nguồn (bộ trong kho) | Lưới tóc (node\|vật liệu\|tam giác) | Đường dẫn trong json → tồn tại? | Bản trong dự án | Kết luận |
|---|---|---|---|---|
| huyen, huyen2_* | Huyen_Toc\|MAT_Toc_F_A.007_den\|14 231 | D:/Downloads/Huyen.glb, Huyen2…blend → không | — | **KHÔNG DÙNG**: tên chứa "huyen", thuộc `BO_HAN_THEO_TEN` (bỏ hẳn) |
| mai | Mai_Toc/Mai_Nguon_toc_an (Hair.002, 17 205), Mai_Toc_cu (4 108) | models/Mai_ao_thun/Mai_ao_thun.glb → có | có | **KHÔNG DÙNG**: `NGUON_GOC` ghi "chua_ro" |
| ada_wong_xanh_tim | Hair.001 17 205 + Hair_0.001 1 694 | models/NV_xanh_tim → có | có | **KHÔNG DÙNG**: trùng người với Mau_xanh (`BO`) |
| ada_wong_mau_xanh | Xanh_Toc (Hair.001, 17 205), Xanh_Toc_mai (2 846) | models/Mau_xanh/Mau_xanh.glb → có | có | Cần hỏi: gốc ada_wong_v2 tải về, đã chỉnh trong dự án; không rõ giấy phép |
| hayley | MI_Hair_NPC001_LOD0 14 231 + Scalp 1 268 | nhan_vat_A/hayley.glb → có | có, thêm AppReady/_goc/Hayley.glb | Cần hỏi: tải về (game), không rõ giấy phép |
| realistic_1 | HairFace.011 8 879 + Scalp 68 | nhan_vat_A/realistic-1-mac-tam.glb → có | có | Cần hỏi: không rõ nguồn gốc |
| women_in_jeans | hair_Transparency 26 042 + scalp 1 236 | D:/Downloads/… → không | AppReady/_goc/women_in_jeans.glb (68 MB) | Cần hỏi: Sketchfab, chưa đọc giấy phép |
| topless_heels | front_hair_Transparency 5 461 | D:/Downloads/… → không | AppReady/_goc/… (113 MB) | Cần hỏi |
| vay_den (aeb09d…) | 9 lưới hair_* tổng 9 729 | D:/Downloads/… → không | AppReady/_goc/aeb09d….glb | Cần hỏi |
| tifa | PC0002_02_Hair 47 308 | D:/Downloads/… → không | AppReady/_goc/tifa_china_dress….glb | Cần hỏi: nhân vật game có bản quyền |
| mint | mint_hair_2 10 050 + swimsuit_hair_01 13 926 | D:/Downloads/model/… → không | AppReady/_goc/mint_swimsuit….glb | Cần hỏi |
| evita, capheny, dyadia, dolia (Arena of Valor) | Evita_Hair 12 294; Capheny_Hair 2 410; ShaoSiYuan_Hair 9 251; Dolia Ren 5 964 / Yu 10 914 | D:/Downloads/… → không | AppReady/_goc hoặc Origin Obj: có evita, capheny, dolia; dyadia không thấy ở đường dẫn đã biết | Cần hỏi: nhân vật game có bản quyền |
| gloria | MI_Hair_NPC002 14 063 + Scalp 1 291 | C:/Users/Tyzen/… → không | models/Origin Obj/gloria.glb | Cần hỏi |
| sci_fi_girl, sinestrea, japanese_school_uniform, tifa_piss, mai_shiranui, dong_the, sci_fi_girl_than_moi | (không có lưới tóc trong `manh_tat_ca`) | — | — | Không áp dụng |

Kết quả đối chiếu với danh sách loại `_thong_ke_ds.py`:
- Không file nào ở trên trùng `thai_school_girl`, `high_school_student` hay `sexy_girl`.
- Chỉ "huyen" bị bỏ hẳn.
- `free_mmo_rpg_female_4k…` (models/AppReady/_goc) là nhân vật nguyên con mà `_phan_loai.md` ghi "chỉ tóc", tức không có quần áo. File này nằm trong `BO` vì tư thế hỏng. Chưa đo.

## (d) Nhận xét cho bước nạp tóc

- **Hệ trục và đơn vị của kho:** các GLB quần áo do Blender xuất theo hệ **Y-up, đơn vị mét, chân ở y = 0**. Người mặc cao 1,4–1,9 m, chuẩn 1,7 m. Ví dụ: `_ket_qua` ghi hộp bao Z-up của Blender ở z 0…1,68; mảnh evita trong GLB nằm ở y 1,08–1,74.
- **Hai file tóc Sketchfab không theo chuẩn của kho:**
  - Cả hai có node gốc `Sketchfab_model` xoay Z-up → Y-up (ma trận xoay −90° quanh X).
  - **ponytail:** chuỗi node phóng to **×4,648**, nhưng IBM của các khớp = 1. Toạ độ thô của lưới có vẻ đã là mét Y-up: đỉnh đầu ở y ≈ 1,47, đuôi ngựa xuống tới y ≈ 0,88, rộng 0,19 m. Nếu áp cả ma trận cảnh thì tóc to gấp ~4,6 lần.
  - **white_hair:** ngược lại, chuỗi node co **×0,01**. Toạ độ thô rộng 0,40 m và cao 0,72 m, theo kiểu cm/100 lệch. Áp ma trận cảnh thì còn vài mm.
  - **Kết luận:** không tin đơn vị của file. Bước nạp nên **khớp tóc vào hộp bao đầu của thân** (tâm, rộng đầu) thay vì dùng ma trận gốc. Khi đọc skin, cần kiểm lại phép skin ở tư thế nghỉ, vì kết quả skin cho ra cùng hệ số ×4,648 và ×0,01 như trên.
  - **Chưa đo:** độ cao tóc so với đầu thân. Thân của `xuong` chưa được nạp chung trong lần khảo sát này.
- **Có phải tách tóc khỏi mảnh khác không:** không cần. Cả hai file chỉ có tóc. Riêng ponytail nên bỏ 2 primitive rác 1 quad (`Object_16`, `Object_17`). Ngoài ra, bộ ponytail chia thành "đầu" (3 lớp Head01–03 chồng nhau, cùng part1/part3) và "đuôi" (Ponytail01–011).
- **Ca thử đầu tiên:** **white_hair** (0,84 MB, 7 649 đỉnh, 3 primitive, 1 ảnh màu chính 512²). File nhỏ, gọn, có normal map.
- **Ca khó:** **ponytail**. File có 20 primitive và 231 thành phần; ba lớp thẻ đầu chồng nhau; đuôi dài đi qua chuỗi 6 khớp; có tên khớp hỏng mã hoá; có hệ số ×4,648. Nếu sau này mở rộng sang tóc trong GLB nhân vật, tifa (47 308 tam giác, một lưới) và vay_den (9 lưới nhỏ) sẽ là các ca khó.
- **Ghi công:** cả hai file theo CC-BY-4.0, nên app hoặc tài liệu phải ghi tên tác giả zHairezt và kèm link nguồn.

## (e) Lệnh và script đã chạy

Tất cả chạy bằng `python -I` trong `C:\Users\Ryzen\AppData\Local\Temp\claude\s\279084766631\scratchpad\khao_sat_toc\`.

- `b1_nguon.py`: liệt kê 26 nguồn trong `_phan_loai.json` và các mảnh giống tóc trong `_ket_qua/*.json`, đổi đường dẫn cũ sang mới (chép logic của `duong_cu.py`), kiểm sự tồn tại. Một mục khớp nhầm, "stocking" của quiet, đã loại bằng tay.
- `soat_kho.py` → `soat_kho.txt`: đọc chunk JSON của 29 GLB cấp 1 trong `quan_ao/` và tìm tên node, mesh, vật liệu giống tóc. Chỉ khớp mảnh pha lê áo choàng của evita.
- `glb_toc.py`, thư viện dùng chung: đọc GLB, accessor, ma trận thế giới, kích thước ảnh từ header PNG/JPEG, tính thành phần liên thông bằng hợp-tìm sau khi hàn đỉnh.
- `do_toc.py <glb> all|toc ra/<ten>.json`: đo theo từng primitive. Kết quả ở `ra/ponytail.json`, `ra/white_hair.json`, `ra/evita_kho.json`.
- `tom_tat.py`: in tóm tắt.
- `bbox_tho.py`, `ti_le_node.py`: so hộp bao thô với hộp bao qua ma trận cảnh, và in hệ số tỉ lệ của node, khớp và IBM.
