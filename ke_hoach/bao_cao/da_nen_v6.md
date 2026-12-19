# Nền cổng N v6 — bảng trước/sau (đợt 13, đổi cổng da)

Cũ = xương phụ #14 (`them_theo(DE_XUAT_14)`) + tư thế `nam_tay` cũ, nền v5. Mới = `them_mac_dinh` (#14 + #18 + #16) + `nam_tay` mới (ngón cái theo trục bảng giới hạn). LBS, k = 6, Antonia. Sinh bằng `tests/nen_v6.rs` (máy in, không sửa tay).

- N mới: nền v5 **45/67** → nền v6 **67/67** (cũ trên nền v5: 67/67). Toàn cục N mới (nền toàn cục v6 = v5): trượt ["the_tich_than"].

| tổ hợp | P /67 | N /67 (v5 → v6) | nắm tay P /30 | lệch T/P mm | \|V thân − 1\| | cắt k w |
|---|---|---|---|---|---|---|
| mặc định | 24 → **32** | 67 → 67 | 0 → **2** | 2.883 → 2.609 | 0.00463 → 0.01047 | 0.0394 → 0.0394 |
| + ngón GOC_GON | 44 → **48** | – → 37 | 20 → **18** | 2.883 → 2.609 | 0.00463 → 0.01047 | 0.0394 → 0.0394 |
| + GOC_GON + DE_XUAT_19 (thông tin) | 44 → **48** | – → 36 | 20 → **18** | 2.883 → 2.609 | 0.00463 → 0.01192 | 0.0394 → 0.0394 |

### Nắm tay + ngón `GOC_GON` (cũ → mới)

- còn trượt leftIndexProximal: ["lat", "loi"] (cũ ["lat", "loi"])
- còn trượt leftMiddleProximal: ["v_min", "lat"] (cũ ["v_min", "lat"])
- còn trượt leftRingProximal: ["v_min", "lat", "loi"] (cũ ["lat", "loi"])
- còn trượt leftLittleProximal: ["v_min", "lat", "loi"] (cũ ["lat", "loi"])
- còn trượt leftThumbMetacarpal: ["v_min"] (cũ ["lat"])
- **MẤT** leftThumbProximal: trượt ["v_max", "loi"] (V 0.981→1.490, r 1.026→0.942, nep 5.000→0.000, gian2 0.000→46.000, bep05 17.000→0.000, cmax 2.234→4.040, cmin 0.328→0.527, loi 1.608→8.415, lom -0.386→0.078)
- còn trượt rightIndexProximal: ["lat", "loi"] (cũ ["lat", "loi"])
- còn trượt rightMiddleProximal: ["v_min", "lat"] (cũ ["v_min", "lat"])
- còn trượt rightRingProximal: ["v_min", "lat", "loi"] (cũ ["lat", "loi"])
- còn trượt rightLittleProximal: ["v_min", "lat", "loi"] (cũ ["lat", "loi"])
- còn trượt rightThumbMetacarpal: ["v_min", "lat"] (cũ ["lat"])
- **MẤT** rightThumbProximal: trượt ["v_max", "loi"] (V 0.982→1.491, r 1.026→0.941, nep 3.000→0.000, gian2 0.000→43.000, bep05 22.000→0.000, cmax 2.234→4.040, cmin 0.181→0.527, loi 1.605→8.412, lom -0.389→0.077)

### Ô `vai_150` — mặc định mới, tư thế cũ → mới (đòn theo `xuong_don.rs`) (cấp P)

| ô | chỉ số | trước | sau |
|---|---|---|---|
| leftUpperArm | V | 0.8810 | 0.9699 |
| leftUpperArm | r | 1.0000 | 1.0000 |
| leftUpperArm | lat | 0.0000 | 0.0000 |
| leftUpperArm | xuyen | 0.0000 | 0.0000 |
| leftUpperArm | nep | 0.0000 | 0.0000 |
| leftUpperArm | gian2 | 52.0000 | 71.0000 |
| leftUpperArm | bep05 | 111.0000 | 66.0000 |
| leftUpperArm | cmax | 4.7247 | 4.1934 |
| leftUpperArm | cmin | 0.2060 | 0.2966 |
| leftUpperArm | loi | 4.7695 | 4.7756 |
| leftUpperArm | lom | -2.5695 | -4.2829 |
| leftUpperArm | **P** | TRƯỢT ["v_min", "bep05", "canh_max", "canh_min"] | TRƯỢT ["bep05", "canh_max", "canh_min"] |
| rightUpperArm | V | 0.9071 | 1.0009 |
| rightUpperArm | r | 1.0000 | 1.0000 |
| rightUpperArm | lat | 0.0000 | 0.0000 |
| rightUpperArm | xuyen | 0.0000 | 0.0000 |
| rightUpperArm | nep | 0.0000 | 0.0000 |
| rightUpperArm | gian2 | 28.0000 | 56.0000 |
| rightUpperArm | bep05 | 102.0000 | 55.0000 |
| rightUpperArm | cmax | 2.8572 | 2.6060 |
| rightUpperArm | cmin | 0.2208 | 0.3073 |
| rightUpperArm | loi | 4.9634 | 4.9637 |
| rightUpperArm | lom | -2.8763 | -5.3033 |
| rightUpperArm | **P** | TRƯỢT ["v_min", "bep05", "canh_min"] | TRƯỢT ["bep05", "canh_min"] |

### Ô `vai_150` — tư thế mới, mặc định mới → `DE_XUAT_19` (+ GOC_GON, ô vai không đổi theo ngón) (cấp P)

| ô | chỉ số | trước | sau |
|---|---|---|---|
| leftUpperArm | V | 0.9699 | 0.9941 |
| leftUpperArm | r | 1.0000 | 1.0000 |
| leftUpperArm | lat | 0.0000 | 0.0000 |
| leftUpperArm | xuyen | 0.0000 | 0.0000 |
| leftUpperArm | nep | 0.0000 | 0.0000 |
| leftUpperArm | gian2 | 71.0000 | 68.0000 |
| leftUpperArm | bep05 | 66.0000 | 23.0000 |
| leftUpperArm | cmax | 4.1934 | 3.6369 |
| leftUpperArm | cmin | 0.2966 | 0.4178 |
| leftUpperArm | loi | 4.7756 | 4.7616 |
| leftUpperArm | lom | -4.2829 | -4.3645 |
| leftUpperArm | **P** | TRƯỢT ["bep05", "canh_max", "canh_min"] | TRƯỢT ["canh_max", "canh_min"] |
| rightUpperArm | V | 1.0009 | 1.0280 |
| rightUpperArm | r | 1.0000 | 0.9999 |
| rightUpperArm | lat | 0.0000 | 0.0000 |
| rightUpperArm | xuyen | 0.0000 | 0.0000 |
| rightUpperArm | nep | 0.0000 | 0.0000 |
| rightUpperArm | gian2 | 56.0000 | 49.0000 |
| rightUpperArm | bep05 | 55.0000 | 22.0000 |
| rightUpperArm | cmax | 2.6060 | 2.2719 |
| rightUpperArm | cmin | 0.3073 | 0.4210 |
| rightUpperArm | loi | 4.9637 | 4.6485 |
| rightUpperArm | lom | -5.3033 | -5.5429 |
| rightUpperArm | **P** | TRƯỢT ["bep05", "canh_min"] | TRƯỢT ["canh_min"] |

**CẢNH BÁO lồi/lõm nền `vai_150` lớn bất thường (ghi số thật, KHÔNG sửa thước):**

- vai_150 leftUpperArm: lồi 4.78 / lõm -4.28 mm (v5, tư thế cũ: 4.63 / -1.88) — > 2× v5 hoặc > 7 mm
- vai_150 rightUpperArm: lồi 4.96 / lõm -5.30 mm (v5, tư thế cũ: 2.01 / -2.31) — > 2× v5 hoặc > 7 mm

### Nền toàn cục |V thân − 1| (đo lại riêng, lượt 3)

v5 = 0,004634 (ngưỡng N ×1,05 = 0,004866); số mới đo được **0.010467** → ≥ 1,0 % → KHÔNG ghi (nền toàn cục v6 giữ v5), DỪNG và báo. Ngưỡng P 2 % giữ. Từng tư thế (cũ = #14 + tư thế cũ; mới = mặc định mới):

| tư thế | cũ | mới |
|---|---|---|
| khuyu_45 | 0.00002 | 0.00002 |
| khuyu_70 | 0.00002 | 0.00002 |
| khuyu_90 | 0.00001 | 0.00001 |
| khuyu_120 | 0.00170 | 0.00001 |
| khuyu_140 | 0.00303 | 0.00003 |
| goi_120 | 0.00187 | 0.00148 |
| hang_90 | 0.00009 | 0.00069 |
| vai_90 | 0.00000 | 0.00136 |
| vai_150 | 0.00085 | 0.01047 |
| co_cui_40 | 0.00134 | 0.00134 |
| co_ngua_40 | 0.00228 | 0.00228 |
| co_xoay_40 | 0.00064 | 0.00064 |
| co_nghieng_40 | 0.00036 | 0.00036 |
| ngoi_xom | 0.00463 | 0.00260 |
| van_than_45 | 0.00417 | 0.00417 |
| van_cang_tay_90 | 0.00072 | 0.00072 |
| nam_tay | 0.00129 | 0.00058 |

## 67 ô: trạng thái và chỉ số đổi (> 1 %, cũ → mới)

| # | tư thế / vùng | đổi nền | P cũ → mới | N cũ (v5) | N mới (v5) | N mới (v6) | chỉ số đổi |
|---|---|---|---|---|---|---|---|
| 1 | khuyu_45/leftLowerArm | **có** | đạt → đạt | đạt | đạt | đạt |  |
| 2 | khuyu_45/rightLowerArm | **có** | đạt → đạt | đạt | đạt | đạt |  |
| 3 | khuyu_70/leftLowerArm | **có** | đạt → đạt | đạt | đạt | đạt |  |
| 4 | khuyu_70/rightLowerArm | **có** | đạt → đạt | đạt | đạt | đạt |  |
| 5 | khuyu_90/leftLowerArm | **có** | đạt → đạt | đạt | đạt | đạt |  |
| 6 | khuyu_90/rightLowerArm | **có** | đạt → đạt | đạt | đạt | đạt |  |
| 7 | khuyu_120/leftLowerArm | **có** | TRƯỢT → đạt | đạt | TRƯỢT | đạt | V 0.916→0.972, gian2 2.000→4.000, cmax 1.512→1.761, loi 3.480→5.187, lom -0.599→-0.385 |
| 8 | khuyu_120/rightLowerArm | **có** | TRƯỢT → đạt | đạt | TRƯỢT | đạt | V 0.915→0.971, gian2 2.000→4.000, cmax 1.512→1.761, loi 3.480→5.192, lom -0.599→-0.385 |
| 9 | khuyu_140/leftLowerArm | **có** | TRƯỢT → đạt | đạt | TRƯỢT | đạt | V 0.864→0.963, gian2 2.000→9.000, bep05 13.000→11.000, cmax 1.600→1.975, cmin 0.443→0.449, loi 3.487→6.652, lom -1.066→-0.637 |
| 10 | khuyu_140/rightLowerArm | **có** | TRƯỢT → đạt | đạt | TRƯỢT | đạt | V 0.863→0.963, gian2 2.000→8.000, bep05 14.000→10.000, cmax 1.600→1.976, cmin 0.443→0.449, loi 3.487→6.659, lom -1.066→-0.636 |
| 11 | goi_120/leftLowerLeg | **có** | đạt → đạt | đạt | đạt | đạt | loi 5.062→5.169, lom -1.731→-1.711 |
| 12 | goi_120/rightLowerLeg | **có** | đạt → đạt | đạt | đạt | đạt | loi 5.078→5.190, lom -1.729→-1.707 |
| 13 | hang_90/leftUpperLeg |  | TRƯỢT → TRƯỢT | đạt | đạt | đạt | xuyen 89.000→91.000, bep05 96.000→97.000, lom -5.346→-5.113 |
| 14 | hang_90/rightUpperLeg |  | TRƯỢT → TRƯỢT | đạt | đạt | đạt | xuyen 80.000→83.000, nep 40.000→42.000, gian2 99.000→98.000, bep05 100.000→102.000, lom -5.341→-5.172 |
| 15 | vai_90/leftUpperArm | **có** | TRƯỢT → đạt | đạt | TRƯỢT | đạt | V 0.968→0.984, loi 3.004→3.974, lom -0.422→-0.436 |
| 16 | vai_90/rightUpperArm | **có** | TRƯỢT → đạt | đạt | TRƯỢT | đạt | V 0.935→0.995, cmax 1.808→1.851, cmin 0.615→0.609, loi 0.501→3.815, lom -0.510→-0.435 |
| 17 | vai_150/leftUpperArm | **có** | TRƯỢT → TRƯỢT | đạt | TRƯỢT | đạt | V 0.879→0.970, gian2 51.000→71.000, bep05 112.000→66.000, cmax 4.718→4.193, cmin 0.208→0.297, loi 4.633→4.776, lom -1.878→-4.283 |
| 18 | vai_150/rightUpperArm | **có** | TRƯỢT → TRƯỢT | đạt | TRƯỢT | đạt | V 0.858→1.001, gian2 22.000→56.000, bep05 108.000→55.000, cmax 2.787→2.606, cmin 0.253→0.307, loi 2.008→4.964, lom -2.306→-5.303 |
| 19 | co_cui_40/neck |  | đạt → đạt | đạt | đạt | đạt |  |
| 20 | co_cui_40/head |  | đạt → đạt | đạt | đạt | đạt |  |
| 21 | co_ngua_40/neck |  | TRƯỢT → TRƯỢT | đạt | đạt | đạt |  |
| 22 | co_ngua_40/head |  | đạt → đạt | đạt | đạt | đạt |  |
| 23 | co_xoay_40/neck |  | đạt → đạt | đạt | đạt | đạt |  |
| 24 | co_xoay_40/head |  | đạt → đạt | đạt | đạt | đạt |  |
| 25 | co_nghieng_40/neck |  | đạt → đạt | đạt | đạt | đạt |  |
| 26 | co_nghieng_40/head |  | đạt → đạt | đạt | đạt | đạt |  |
| 27 | ngoi_xom/leftUpperLeg |  | TRƯỢT → TRƯỢT | đạt | đạt | đạt | lat 103.000→105.000, xuyen 233.000→227.000, cmin 0.198→0.203, lom -7.370→-6.752 |
| 28 | ngoi_xom/rightUpperLeg |  | TRƯỢT → TRƯỢT | đạt | đạt | đạt | xuyen 237.000→231.000, lom -7.349→-6.793 |
| 29 | ngoi_xom/leftLowerLeg | **có** | đạt → đạt | đạt | đạt | đạt | loi 5.408→5.465 |
| 30 | ngoi_xom/rightLowerLeg | **có** | đạt → đạt | đạt | đạt | đạt | gian2 22.000→23.000, loi 5.415→5.475 |
| 31 | ngoi_xom/leftFoot |  | đạt → đạt | đạt | đạt | đạt |  |
| 32 | ngoi_xom/rightFoot |  | đạt → đạt | đạt | đạt | đạt |  |
| 33 | van_than_45/spine |  | đạt → đạt | đạt | đạt | đạt |  |
| 34 | van_than_45/chest |  | đạt → đạt | đạt | đạt | đạt |  |
| 35 | van_than_45/upperChest |  | đạt → đạt | đạt | đạt | đạt |  |
| 36 | van_cang_tay_90/leftLowerArm |  | đạt → đạt | đạt | đạt | đạt |  |
| 37 | van_cang_tay_90/rightLowerArm |  | đạt → đạt | đạt | đạt | đạt |  |
| 38 | nam_tay/leftIndexProximal | **có** | TRƯỢT → TRƯỢT | đạt | TRƯỢT | đạt | V 0.849→0.979, lat 72.000→70.000, xuyen 778.000→348.000, nep 109.000→100.000, gian2 12.000→82.000, bep05 489.000→412.000, cmax 2.339→3.425, loi 0.018→13.339, lom -4.795→-4.085 |
| 39 | nam_tay/leftIndexIntermediate | **có** | TRƯỢT → TRƯỢT | đạt | đạt | đạt |  |
| 40 | nam_tay/leftIndexDistal | **có** | TRƯỢT → TRƯỢT | đạt | đạt | đạt |  |
| 41 | nam_tay/leftMiddleProximal | **có** | TRƯỢT → TRƯỢT | đạt | TRƯỢT | đạt | V 0.718→0.812, lat 72.000→70.000, xuyen 751.000→386.000, nep 114.000→105.000, gian2 12.000→82.000, bep05 532.000→455.000, cmax 2.339→3.425, loi 0.000→0.007 |
| 42 | nam_tay/leftMiddleIntermediate | **có** | TRƯỢT → TRƯỢT | đạt | đạt | đạt |  |
| 43 | nam_tay/leftMiddleDistal | **có** | TRƯỢT → TRƯỢT | đạt | đạt | đạt |  |
| 44 | nam_tay/leftRingProximal | **có** | TRƯỢT → TRƯỢT | đạt | TRƯỢT | đạt | V 0.659→0.707, lat 72.000→70.000, xuyen 501.000→436.000, nep 120.000→111.000, gian2 12.000→82.000, bep05 534.000→458.000, cmax 2.339→3.425 |
| 45 | nam_tay/leftRingIntermediate | **có** | TRƯỢT → TRƯỢT | đạt | đạt | đạt |  |
| 46 | nam_tay/leftRingDistal | **có** | TRƯỢT → TRƯỢT | đạt | đạt | đạt |  |
| 47 | nam_tay/leftLittleProximal | **có** | TRƯỢT → TRƯỢT | đạt | TRƯỢT | đạt | V 0.743→0.766, lat 60.000→59.000, nep 93.000→87.000, gian2 12.000→55.000, bep05 400.000→349.000, cmax 2.339→3.425 |
| 48 | nam_tay/leftLittleIntermediate | **có** | TRƯỢT → TRƯỢT | đạt | đạt | đạt |  |
| 49 | nam_tay/leftLittleDistal | **có** | TRƯỢT → TRƯỢT | đạt | đạt | đạt |  |
| 50 | nam_tay/leftThumbMetacarpal | **có** | TRƯỢT → đạt | đạt | TRƯỢT | đạt | V 0.961→0.940, r 0.745→1.073, lat 2.000→0.000, nep 9.000→0.000, gian2 0.000→70.000, bep05 65.000→6.000, cmax 1.789→3.425, cmin 0.218→0.455, lom -0.409→-1.475 |
| 51 | nam_tay/leftThumbProximal | **có** | TRƯỢT → TRƯỢT | đạt | TRƯỢT | đạt | V 0.705→1.200, r 0.936→0.891, lat 1.000→0.000, nep 7.000→4.000, gian2 0.000→44.000, bep05 56.000→18.000, cmax 1.789→2.937, cmin 0.296→0.356, loi 0.603→7.320, lom -1.968→-0.290 |
| 52 | nam_tay/leftThumbDistal | **có** | TRƯỢT → TRƯỢT | đạt | TRƯỢT | đạt | V 0.835→0.822, nep 3.000→4.000, gian2 0.000→1.000, cmax 1.515→2.256, cmin 0.413→0.356, loi 0.182→0.174, lom -0.796→-0.945 |
| 53 | nam_tay/rightIndexProximal | **có** | TRƯỢT → TRƯỢT | đạt | TRƯỢT | đạt | V 0.852→0.978, lat 80.000→76.000, xuyen 774.000→341.000, nep 121.000→110.000, gian2 13.000→82.000, bep05 496.000→417.000, cmax 2.339→3.425, loi 0.018→13.339, lom -4.795→-4.085 |
| 54 | nam_tay/rightIndexIntermediate | **có** | TRƯỢT → TRƯỢT | đạt | đạt | đạt |  |
| 55 | nam_tay/rightIndexDistal | **có** | TRƯỢT → TRƯỢT | đạt | đạt | đạt |  |
| 56 | nam_tay/rightMiddleProximal | **có** | TRƯỢT → TRƯỢT | đạt | TRƯỢT | đạt | V 0.721→0.818, lat 80.000→76.000, xuyen 753.000→381.000, nep 125.000→114.000, gian2 13.000→82.000, bep05 538.000→459.000, cmax 2.339→3.425, loi -0.000→0.007 |
| 57 | nam_tay/rightMiddleIntermediate | **có** | TRƯỢT → TRƯỢT | đạt | đạt | đạt |  |
| 58 | nam_tay/rightMiddleDistal | **có** | TRƯỢT → TRƯỢT | đạt | đạt | đạt |  |
| 59 | nam_tay/rightRingProximal | **có** | TRƯỢT → TRƯỢT | đạt | TRƯỢT | đạt | V 0.658→0.707, lat 80.000→76.000, xuyen 502.000→430.000, nep 130.000→119.000, gian2 13.000→82.000, bep05 541.000→463.000, cmax 2.339→3.425 |
| 60 | nam_tay/rightRingIntermediate | **có** | TRƯỢT → TRƯỢT | đạt | đạt | đạt |  |
| 61 | nam_tay/rightRingDistal | **có** | TRƯỢT → TRƯỢT | đạt | đạt | đạt |  |
| 62 | nam_tay/rightLittleProximal | **có** | TRƯỢT → TRƯỢT | đạt | TRƯỢT | đạt | V 0.745→0.769, lat 62.000→60.000, nep 100.000→92.000, gian2 13.000→55.000, bep05 404.000→352.000, cmax 2.339→3.425 |
| 63 | nam_tay/rightLittleIntermediate | **có** | TRƯỢT → TRƯỢT | đạt | đạt | đạt |  |
| 64 | nam_tay/rightLittleDistal | **có** | TRƯỢT → TRƯỢT | đạt | đạt | đạt |  |
| 65 | nam_tay/rightThumbMetacarpal | **có** | TRƯỢT → đạt | đạt | TRƯỢT | đạt | V 0.961→0.941, r 0.745→1.073, lat 4.000→0.000, nep 11.000→0.000, gian2 0.000→69.000, bep05 67.000→5.000, cmax 1.743→3.425, cmin 0.218→0.455, lom -0.409→-1.475 |
| 66 | nam_tay/rightThumbProximal | **có** | TRƯỢT → TRƯỢT | đạt | TRƯỢT | đạt | V 0.706→1.199, r 0.936→0.891, lat 3.000→0.000, nep 8.000→4.000, gian2 0.000→44.000, bep05 57.000→19.000, cmax 1.520→2.859, cmin 0.292→0.356, loi 0.603→7.320, lom -1.968→-0.290 |
| 67 | nam_tay/rightThumbDistal | **có** | TRƯỢT → TRƯỢT | đạt | TRƯỢT | đạt | V 0.834→0.822, nep 3.000→4.000, gian2 0.000→1.000, cmax 1.456→1.993, cmin 0.413→0.356, loi 0.181→0.174, lom -0.796→-0.946 |

## Nền ô đổi (v5 → v6)

| tư thế / vùng | v5 | v6 |
|---|---|---|
| khuyu_45/leftLowerArm | V 0.998 · lật 0 · xuyên 0 · nếp 0 · giãn2 0 · bẹp 0 · cmax 1.088 · lồi 0.597 · lõm 0.026 | V 0.998 · lật 0 · xuyên 0 · nếp 0 · giãn2 0 · bẹp 0 · cmax 1.088 · lồi 0.597 · lõm 0.026 |
| khuyu_45/rightLowerArm | V 0.998 · lật 0 · xuyên 0 · nếp 0 · giãn2 0 · bẹp 0 · cmax 1.088 · lồi 0.598 · lõm 0.026 | V 0.998 · lật 0 · xuyên 0 · nếp 0 · giãn2 0 · bẹp 0 · cmax 1.088 · lồi 0.598 · lõm 0.026 |
| khuyu_70/leftLowerArm | V 0.991 · lật 0 · xuyên 0 · nếp 0 · giãn2 0 · bẹp 0 · cmax 1.291 · lồi 1.984 · lõm -0.004 | V 0.991 · lật 0 · xuyên 0 · nếp 0 · giãn2 0 · bẹp 0 · cmax 1.291 · lồi 1.984 · lõm -0.004 |
| khuyu_70/rightLowerArm | V 0.990 · lật 0 · xuyên 0 · nếp 0 · giãn2 0 · bẹp 0 · cmax 1.291 · lồi 1.986 · lõm -0.004 | V 0.990 · lật 0 · xuyên 0 · nếp 0 · giãn2 0 · bẹp 0 · cmax 1.291 · lồi 1.986 · lõm -0.004 |
| khuyu_90/leftLowerArm | V 0.984 · lật 0 · xuyên 0 · nếp 0 · giãn2 0 · bẹp 0 · cmax 1.469 · lồi 3.193 · lõm -0.109 | V 0.984 · lật 0 · xuyên 0 · nếp 0 · giãn2 0 · bẹp 0 · cmax 1.469 · lồi 3.193 · lõm -0.109 |
| khuyu_90/rightLowerArm | V 0.983 · lật 0 · xuyên 0 · nếp 0 · giãn2 0 · bẹp 0 · cmax 1.469 · lồi 3.196 · lõm -0.109 | V 0.983 · lật 0 · xuyên 0 · nếp 0 · giãn2 0 · bẹp 0 · cmax 1.469 · lồi 3.196 · lõm -0.109 |
| khuyu_120/leftLowerArm | V 0.916 · lật 0 · xuyên 0 · nếp 0 · giãn2 2 · bẹp 3 · cmax 1.512 · lồi 3.480 · lõm -0.599 | V 0.972 · lật 0 · xuyên 0 · nếp 0 · giãn2 4 · bẹp 3 · cmax 1.761 · lồi 5.187 · lõm -0.385 |
| khuyu_120/rightLowerArm | V 0.915 · lật 0 · xuyên 0 · nếp 0 · giãn2 2 · bẹp 1 · cmax 1.512 · lồi 3.480 · lõm -0.599 | V 0.971 · lật 0 · xuyên 0 · nếp 0 · giãn2 4 · bẹp 1 · cmax 1.761 · lồi 5.192 · lõm -0.385 |
| khuyu_140/leftLowerArm | V 0.864 · lật 0 · xuyên 0 · nếp 0 · giãn2 2 · bẹp 13 · cmax 1.600 · lồi 3.487 · lõm -1.066 | V 0.963 · lật 0 · xuyên 0 · nếp 0 · giãn2 9 · bẹp 11 · cmax 1.975 · lồi 6.652 · lõm -0.637 |
| khuyu_140/rightLowerArm | V 0.863 · lật 0 · xuyên 0 · nếp 0 · giãn2 2 · bẹp 14 · cmax 1.600 · lồi 3.487 · lõm -1.066 | V 0.963 · lật 0 · xuyên 0 · nếp 0 · giãn2 8 · bẹp 10 · cmax 1.976 · lồi 6.659 · lõm -0.636 |
| goi_120/leftLowerLeg | V 0.979 · lật 0 · xuyên 0 · nếp 0 · giãn2 11 · bẹp 5 · cmax 2.237 · lồi 5.062 · lõm -1.731 | V 0.982 · lật 0 · xuyên 0 · nếp 0 · giãn2 11 · bẹp 5 · cmax 2.238 · lồi 5.169 · lõm -1.711 |
| goi_120/rightLowerLeg | V 0.978 · lật 0 · xuyên 0 · nếp 0 · giãn2 11 · bẹp 4 · cmax 2.237 · lồi 5.078 · lõm -1.728 | V 0.981 · lật 0 · xuyên 0 · nếp 0 · giãn2 11 · bẹp 4 · cmax 2.239 · lồi 5.190 · lõm -1.707 |
| vai_90/leftUpperArm | V 0.968 · lật 0 · xuyên 0 · nếp 0 · giãn2 10 · bẹp 0 · cmax 2.599 · lồi 3.004 · lõm -0.422 | V 0.984 · lật 0 · xuyên 0 · nếp 0 · giãn2 10 · bẹp 0 · cmax 2.625 · lồi 3.974 · lõm -0.436 |
| vai_90/rightUpperArm | V 0.935 · lật 0 · xuyên 0 · nếp 0 · giãn2 2 · bẹp 0 · cmax 1.808 · lồi 0.501 · lõm -0.510 | V 0.995 · lật 0 · xuyên 0 · nếp 0 · giãn2 2 · bẹp 0 · cmax 1.851 · lồi 3.815 · lõm -0.435 |
| vai_150/leftUpperArm | V 0.879 · lật 0 · xuyên 0 · nếp 0 · giãn2 51 · bẹp 112 · cmax 4.718 · lồi 4.633 · lõm -1.878 | V 0.970 · lật 0 · xuyên 0 · nếp 0 · giãn2 71 · bẹp 66 · cmax 4.193 · lồi 4.776 · lõm -4.283 |
| vai_150/rightUpperArm | V 0.858 · lật 0 · xuyên 0 · nếp 0 · giãn2 22 · bẹp 108 · cmax 2.787 · lồi 2.008 · lõm -2.306 | V 1.001 · lật 0 · xuyên 0 · nếp 0 · giãn2 56 · bẹp 55 · cmax 2.606 · lồi 4.964 · lõm -5.303 |
| ngoi_xom/leftLowerLeg | V 0.956 · lật 0 · xuyên 27 · nếp 0 · giãn2 23 · bẹp 37 · cmax 2.465 · lồi 5.408 · lõm -2.645 | V 0.957 · lật 0 · xuyên 27 · nếp 0 · giãn2 23 · bẹp 37 · cmax 2.466 · lồi 5.465 · lõm -2.635 |
| ngoi_xom/rightLowerLeg | V 0.954 · lật 0 · xuyên 27 · nếp 0 · giãn2 22 · bẹp 37 · cmax 2.465 · lồi 5.415 · lõm -2.644 | V 0.956 · lật 0 · xuyên 27 · nếp 0 · giãn2 23 · bẹp 37 · cmax 2.466 · lồi 5.475 · lõm -2.633 |
| nam_tay/leftIndexProximal | V 0.849 · lật 72 · xuyên 778 · nếp 109 · giãn2 12 · bẹp 489 · cmax 2.339 · lồi 0.018 · lõm -4.795 | V 0.979 · lật 70 · xuyên 348 · nếp 100 · giãn2 82 · bẹp 412 · cmax 3.425 · lồi 13.339 · lõm -4.085 |
| nam_tay/leftIndexIntermediate | V 0.489 · lật 10 · xuyên 34 · nếp 22 · giãn2 6 · bẹp 99 · cmax 2.339 · lồi -0.041 · lõm -3.595 | V 0.489 · lật 10 · xuyên 34 · nếp 22 · giãn2 6 · bẹp 100 · cmax 2.339 · lồi -0.041 · lõm -3.595 |
| nam_tay/leftIndexDistal | V 0.748 · lật 0 · xuyên 0 · nếp 6 · giãn2 0 · bẹp 44 · cmax 1.318 · lồi 0.376 · lõm -1.462 | V 0.748 · lật 0 · xuyên 0 · nếp 6 · giãn2 0 · bẹp 44 · cmax 1.318 · lồi 0.376 · lõm -1.462 |
| nam_tay/leftMiddleProximal | V 0.718 · lật 72 · xuyên 751 · nếp 114 · giãn2 12 · bẹp 532 · cmax 2.339 · lồi -0.000 · lõm -3.792 | V 0.812 · lật 70 · xuyên 386 · nếp 105 · giãn2 82 · bẹp 455 · cmax 3.425 · lồi 0.007 · lõm -3.792 |
| nam_tay/leftMiddleIntermediate | V 0.554 · lật 22 · xuyên 37 · nếp 19 · giãn2 5 · bẹp 90 · cmax 2.252 · lồi -0.019 · lõm -3.509 | V 0.554 · lật 22 · xuyên 37 · nếp 19 · giãn2 5 · bẹp 90 · cmax 2.252 · lồi -0.019 · lõm -3.509 |
| nam_tay/leftMiddleDistal | V 0.748 · lật 0 · xuyên 0 · nếp 4 · giãn2 0 · bẹp 36 · cmax 1.529 · lồi 0.000 · lõm -1.452 | V 0.748 · lật 0 · xuyên 0 · nếp 4 · giãn2 0 · bẹp 36 · cmax 1.529 · lồi 0.000 · lõm -1.452 |
| nam_tay/leftRingProximal | V 0.659 · lật 72 · xuyên 501 · nếp 120 · giãn2 12 · bẹp 534 · cmax 2.339 · lồi 3.226 · lõm -4.074 | V 0.707 · lật 70 · xuyên 436 · nếp 111 · giãn2 82 · bẹp 458 · cmax 3.425 · lồi 3.226 · lõm -4.074 |
| nam_tay/leftRingIntermediate | V 0.605 · lật 16 · xuyên 37 · nếp 24 · giãn2 0 · bẹp 85 · cmax 1.867 · lồi -0.000 · lõm -2.940 | V 0.605 · lật 16 · xuyên 37 · nếp 24 · giãn2 0 · bẹp 85 · cmax 1.867 · lồi -0.000 · lõm -2.940 |
| nam_tay/leftRingDistal | V 0.758 · lật 0 · xuyên 0 · nếp 6 · giãn2 0 · bẹp 37 · cmax 1.555 · lồi 0.006 · lõm -1.410 | V 0.758 · lật 0 · xuyên 0 · nếp 6 · giãn2 0 · bẹp 37 · cmax 1.555 · lồi 0.006 · lõm -1.410 |
| nam_tay/leftLittleProximal | V 0.743 · lật 60 · xuyên 289 · nếp 93 · giãn2 12 · bẹp 400 · cmax 2.339 · lồi -0.000 · lõm -4.703 | V 0.766 · lật 59 · xuyên 289 · nếp 87 · giãn2 55 · bẹp 349 · cmax 3.425 · lồi 0.000 · lõm -4.703 |
| nam_tay/leftLittleIntermediate | V 0.650 · lật 14 · xuyên 31 · nếp 21 · giãn2 0 · bẹp 77 · cmax 2.042 · lồi -0.000 · lõm -2.116 | V 0.650 · lật 14 · xuyên 31 · nếp 21 · giãn2 0 · bẹp 77 · cmax 2.042 · lồi 0.000 · lõm -2.116 |
| nam_tay/leftLittleDistal | V 0.739 · lật 0 · xuyên 0 · nếp 5 · giãn2 0 · bẹp 29 · cmax 1.500 · lồi 0.114 · lõm -1.074 | V 0.739 · lật 0 · xuyên 0 · nếp 5 · giãn2 0 · bẹp 29 · cmax 1.500 · lồi 0.114 · lõm -1.074 |
| nam_tay/leftThumbMetacarpal | V 0.961 · lật 2 · xuyên 0 · nếp 9 · giãn2 0 · bẹp 65 · cmax 1.789 · lồi 0.000 · lõm -0.409 | V 0.940 · lật 0 · xuyên 0 · nếp 0 · giãn2 70 · bẹp 6 · cmax 3.425 · lồi -0.000 · lõm -1.475 |
| nam_tay/leftThumbProximal | V 0.705 · lật 1 · xuyên 0 · nếp 7 · giãn2 0 · bẹp 56 · cmax 1.789 · lồi 0.603 · lõm -1.968 | V 1.200 · lật 0 · xuyên 0 · nếp 4 · giãn2 44 · bẹp 18 · cmax 2.937 · lồi 7.320 · lõm -0.290 |
| nam_tay/leftThumbDistal | V 0.835 · lật 0 · xuyên 0 · nếp 3 · giãn2 0 · bẹp 18 · cmax 1.514 · lồi 0.181 · lõm -0.796 | V 0.822 · lật 0 · xuyên 0 · nếp 4 · giãn2 1 · bẹp 18 · cmax 2.256 · lồi 0.174 · lõm -0.945 |
| nam_tay/rightIndexProximal | V 0.852 · lật 80 · xuyên 774 · nếp 121 · giãn2 13 · bẹp 496 · cmax 2.339 · lồi 0.018 · lõm -4.795 | V 0.978 · lật 76 · xuyên 341 · nếp 110 · giãn2 82 · bẹp 417 · cmax 3.425 · lồi 13.339 · lõm -4.085 |
| nam_tay/rightIndexIntermediate | V 0.488 · lật 15 · xuyên 31 · nếp 24 · giãn2 6 · bẹp 99 · cmax 2.339 · lồi -0.041 · lõm -3.595 | V 0.488 · lật 15 · xuyên 31 · nếp 24 · giãn2 6 · bẹp 100 · cmax 2.339 · lồi -0.041 · lõm -3.595 |
| nam_tay/rightIndexDistal | V 0.748 · lật 0 · xuyên 0 · nếp 5 · giãn2 0 · bẹp 44 · cmax 1.318 · lồi 0.376 · lõm -1.462 | V 0.748 · lật 0 · xuyên 0 · nếp 5 · giãn2 0 · bẹp 44 · cmax 1.318 · lồi 0.376 · lõm -1.462 |
| nam_tay/rightMiddleProximal | V 0.721 · lật 80 · xuyên 753 · nếp 125 · giãn2 13 · bẹp 538 · cmax 2.339 · lồi -0.000 · lõm -3.792 | V 0.818 · lật 76 · xuyên 381 · nếp 114 · giãn2 82 · bẹp 459 · cmax 3.425 · lồi 0.007 · lõm -3.792 |
| nam_tay/rightMiddleIntermediate | V 0.554 · lật 22 · xuyên 40 · nếp 25 · giãn2 6 · bẹp 89 · cmax 2.252 · lồi -0.019 · lõm -3.509 | V 0.554 · lật 22 · xuyên 40 · nếp 25 · giãn2 6 · bẹp 89 · cmax 2.252 · lồi -0.019 · lõm -3.509 |
| nam_tay/rightMiddleDistal | V 0.750 · lật 0 · xuyên 0 · nếp 4 · giãn2 0 · bẹp 35 · cmax 1.529 · lồi 0.000 · lõm -1.452 | V 0.750 · lật 0 · xuyên 0 · nếp 4 · giãn2 0 · bẹp 35 · cmax 1.529 · lồi 0.000 · lõm -1.452 |
| nam_tay/rightRingProximal | V 0.658 · lật 80 · xuyên 502 · nếp 130 · giãn2 13 · bẹp 541 · cmax 2.339 · lồi 3.226 · lõm -4.074 | V 0.707 · lật 76 · xuyên 430 · nếp 119 · giãn2 82 · bẹp 463 · cmax 3.425 · lồi 3.226 · lõm -4.074 |
| nam_tay/rightRingIntermediate | V 0.607 · lật 15 · xuyên 30 · nếp 20 · giãn2 0 · bẹp 86 · cmax 1.867 · lồi -0.000 · lõm -2.940 | V 0.607 · lật 15 · xuyên 30 · nếp 20 · giãn2 0 · bẹp 86 · cmax 1.867 · lồi -0.000 · lõm -2.940 |
| nam_tay/rightRingDistal | V 0.758 · lật 0 · xuyên 0 · nếp 5 · giãn2 0 · bẹp 38 · cmax 1.555 · lồi 0.006 · lõm -1.410 | V 0.758 · lật 0 · xuyên 0 · nếp 5 · giãn2 0 · bẹp 38 · cmax 1.555 · lồi 0.006 · lõm -1.410 |
| nam_tay/rightLittleProximal | V 0.745 · lật 62 · xuyên 293 · nếp 100 · giãn2 13 · bẹp 404 · cmax 2.339 · lồi -0.000 · lõm -4.703 | V 0.769 · lật 60 · xuyên 293 · nếp 92 · giãn2 55 · bẹp 352 · cmax 3.425 · lồi 0.000 · lõm -4.703 |
| nam_tay/rightLittleIntermediate | V 0.646 · lật 15 · xuyên 36 · nếp 23 · giãn2 0 · bẹp 74 · cmax 2.042 · lồi -0.000 · lõm -2.116 | V 0.646 · lật 15 · xuyên 36 · nếp 23 · giãn2 0 · bẹp 74 · cmax 2.042 · lồi 0.000 · lõm -2.116 |
| nam_tay/rightLittleDistal | V 0.739 · lật 0 · xuyên 0 · nếp 4 · giãn2 0 · bẹp 29 · cmax 1.500 · lồi 0.114 · lõm -1.074 | V 0.739 · lật 0 · xuyên 0 · nếp 4 · giãn2 0 · bẹp 29 · cmax 1.500 · lồi 0.114 · lõm -1.074 |
| nam_tay/rightThumbMetacarpal | V 0.961 · lật 4 · xuyên 0 · nếp 11 · giãn2 0 · bẹp 67 · cmax 1.743 · lồi 0.000 · lõm -0.409 | V 0.941 · lật 0 · xuyên 0 · nếp 0 · giãn2 69 · bẹp 5 · cmax 3.425 · lồi 0.000 · lõm -1.475 |
| nam_tay/rightThumbProximal | V 0.706 · lật 3 · xuyên 0 · nếp 8 · giãn2 0 · bẹp 57 · cmax 1.520 · lồi 0.603 · lõm -1.968 | V 1.199 · lật 0 · xuyên 0 · nếp 4 · giãn2 44 · bẹp 19 · cmax 2.859 · lồi 7.320 · lõm -0.290 |
| nam_tay/rightThumbDistal | V 0.834 · lật 0 · xuyên 0 · nếp 3 · giãn2 0 · bẹp 19 · cmax 1.456 · lồi 0.181 · lõm -0.796 | V 0.822 · lật 0 · xuyên 0 · nếp 4 · giãn2 1 · bẹp 19 · cmax 1.993 · lồi 0.174 · lõm -0.946 |

## Nền |V thân − 1| riêng theo tư thế (2026-12-12, điều phối quyết)

**Trước:** toàn cục N so max qua 17 tư thế của |V thân − 1| với nền chung 0,004634 × 1,05 → trượt `the_tich_than` (vì `vai_150`).
**Sau:** mỗi tư thế so với nền của chính nó × 1,05. `vai_150` có nền riêng **0,010467** (trần cứng 0,011); 16 tư thế còn lại giữ nền chung 0,004634 (không đổi số nào). Ngưỡng P (0,02) giữ nguyên; v5/v4 và mọi golden cũ giữ nguyên. Toàn cục N: trượt → **đạt**.

Lý do: đổi trục đòn của tư thế `vai_150` (xương đòn nâng đúng chuyển động của app): tư thế cũ 0,00008 → trục cũ 0,00958 → đúng app **0,010467**.

| tư thế | \|V thân − 1\| | tư thế | \|V thân − 1\| |
|---|---|---|---|
| khuyu_45 | 0,00002 | co_cui_40 | 0,00134 |
| khuyu_70 | 0,00002 | co_ngua_40 | 0,00228 |
| khuyu_90 | 0,00001 | co_xoay_40 | 0,00064 |
| khuyu_120 | 0,00001 | co_nghieng_40 | 0,00036 |
| khuyu_140 | 0,00003 | ngoi_xom | 0,00260 |
| goi_120 | 0,00148 | van_cang_tay_90 | 0,00072 |
| hang_90 | 0,00069 | nam_tay | 0,00058 |
| vai_90 | 0,00136 | van_than_45 | 0,004175 (max trong 16 tư thế còn lại) |
| **vai_150** | **0,010467** | | |

Nơi ghi: Rust `nen_o::NEN_V_THAN_RIENG_V6` + `nen_o::v_than_dat` (dùng ở `cong.rs`); golden `vang/da/nen_tong_k6_v6.json` (khoá `the_tich_than_rieng`; npz không đổi); sinh bởi `vang_py/_sinh_da_do_nen_v6.py`. Bản trước: `nen_tong_k6_v6c.json`, `da_nen_v6c.md`. Test: `tests/nen_v_than_rieng.rs`.
