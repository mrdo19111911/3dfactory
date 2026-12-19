# Nguon: toc MakeHuman (tai 2026-12-18)

## Tep tai ve (curl -L --fail, khong dang nhap, khong tieu de dac biet; ca hai la zip that, testzip OK, khong co duong dan `..`/tuyet doi, khong co tep chay duoc/script)
| URL | ngay gio tai | byte | SHA-256 |
|-|-|-|-|
| https://files.makehumancommunity.org/asset_packs/hair01/hair01_cc0.zip | 2026-12-18 ~19:15-19:16 (+0700) | 227775853 | 49445d69848a313ec41a9970f6a0fe4bcf925c9f1c6ef40a76f119c2e07940c9 |
| https://files.makehumancommunity.org/asset_packs/makehuman_system_assets/makehuman_system_assets_cc0.zip | 2026-12-18 ~19:15 (+0700) | 280737770 | b542127a8e25547c7c29c19f2d1d2adb9a664c80396ecd694095dbc8028a0107 |
(Gio bat dau lenh tai: 19:15:26. Kich thuoc thuc te lon hon "khoang" trong ke hoach: 217 / 267 MiB = 227.8 / 280.7 MB.)
Tep nam o `tai_ve/hair01/` va `tai_ve/system/`. Khong xoa.

## Giai nen
- `giai_nen/hair01/`: ca goi (145 tep: 25 kieu toc + `packs/hair01.json`).
- `giai_nen/system_toc/`: CHI `hair/` cua goi system (51 tep, 10 kieu). Cac phan khac (quan ao, da, rang, long may...) KHONG giai nen. (Doc rieng `packs/makehuman_system_assets.json` trong bo nho de lay giay phep: `_log/dot_1812f/toc_mang/system_packs.json`.)
- Giai nen bang `_cong_cu_toc/giai_nen.py` (kiem duong dan tung tep, dich phai rong).

## Giay phep - CHU Y: hai nguon ghi khong khop
1. Goi (`packs/*.json` + ten tep zip `_cc0`): TAT CA 35 kieu ghi "CC0". Trang goi: static.makehumancommunity.org/assets/assetpacks/{hair01,makehuman_system_assets}.html.
2. Dong ghi trong chinh tep `.mhclo` cua 25 kieu hair01 CHO THAY KHAC:
   - CC0 (khop): toigo_* (6, tac gia ghi "MRT"), culturalibre_hair_05/06, faydaen_hair_1, cortu_* (4, dong dau "Cortu Johnstone - CC0").
   - **AGPL3** (khac CC0): culturalibre_hair_01, culturalibre_hair_02, elvs_double_mh_braid, elvs_french_braid_variation, elvs_unkempt_french_braid, learning_anime_hair, littleright_bobcut_hair, rehmanpolanski_hair_bun_brown, sonntag78_blond_with_headband, sonntag78_junglebook_hair.
   - **CC BY** (khac CC0, phai neu tac gia): elvs_reverse_french_braid_bun ("CC_by", tac gia Elvaerwyn); o4saken_long01 ("CC BY 4.0", tac gia "04saken").
   - 10 kieu system: dau tep ghi ro "explicitly released as CC0 in september 2020" (Data Collection AB, Joel Palmius, Jonas Hauquier), json cung ghi CC0. Khop.
   Nghia la: dong header co the la di san cu truoc khi goi duoc phat hanh lai CC0; chua xac minh. De an toan, chi dung nhom "CC0 khop" + system.
3. Tac gia theo json: Cortu, culturalibre (hair_01/02/05/06), Elvaerwyn (4 kieu elvs_), Faydaen, learning, littleright, punkduck (goc o4saken), RehmanPolanski, sonntag78, MargaretToigo (6), makehuman_system (10). Xem them `DANH_MUC.md`.

## Ghi chu
- Chi giai nen phan toc cua goi system.
- Moi toc la "proxy" MakeHuman: `basemesh hm08`, gan theo dinh luoi nguoi MakeHuman (`.mhclo` + `.obj` + `.mhmat` + anh). Don vi: decimet cua MakeHuman.
- Script phan tich o `ngoai/_cong_cu_toc/`, chay `python -I`.

## LUOT 2 (2026-12-18, tai luc 19:23:23-19:23:43 +0700)
Quyet dinh cua nguoi dung (nguyen van, qua agent chinh): "lay het ve, khong quan tam giay phep, vi toi chi dung ca nhan thoi, khong thuong mai". Giay phep tung kieu van ghi lai nguyen van o DANH_MUC.md (cot "GP file").
| URL | byte | SHA-256 |
|-|-|-|
| https://files.makehumancommunity.org/asset_packs/hair02/hair02_ccby.zip | 72283345 | c681e5efd37df4007a52253a8d071aedbfe3b614f199d8dae4ae76d5bd7d95c9 |
| https://files.makehumancommunity.org/asset_packs/hair03/hair03_ccby.zip | 40087657 | 776c277cb6bcebc32907e05fa94d119e48742cdc1c34183996fc3e65e17a2740 |
- Tai ve `tai_ve/hair02/`, `tai_ve/hair03/`; giai nen ca goi vao `giai_nen/hair02/` (124 tep, 21 kieu), `giai_nen/hair03/` (75 tep, 14 kieu). Zip sach: khong `..`, khong duong dan tuyet doi, khong tep chay duoc.
- Giay phep trong .mhclo: hair02 phan lon "CC_by"/"CC-BY" (tac gia Elvaerwyn), RIENG elvs_witchy_lil_bob ghi AGPL3 (tac gia "Unknown"); hair03: culturalibre_11..18 cc-by; o4saken_* CC BY 4.0; punkduck_alpha7_* (4) va grinsegold_* (2) ghi AGPL3. packs/*.json ghi CC-BY cho tat ca.
- 8 kieu hair02 co anh PNG ma PIL khong mo duoc (co chunk zTXt/iCCP); chi doc IHDR (kich thuoc, kenh); khong biet alpha min-max.

## LUOT 3 - luoi goc base.obj cho DAU MAU (G-5, 2026-12-18 19:39:15 +0700)
| URL | byte | SHA-256 |
|-|-|-|
| https://raw.githubusercontent.com/makehumancommunity/makehuman/master/makehuman/data/3dobjs/base.obj | 1749303 | 8e761e6624b8f54536409135d1636da63b32486a90d4897f84e121d144f6fb4c |
- curl -L --fail, khong dang nhap. Tep nam o `tai_ve/base/base.obj`. Dau tep: "basemesh hm08", CC0 (Data Collection AB, Joel Palmius, Jonas Hauquier, 09/2020). 19158 dinh, nhom `body` + `helper-*` + `joint-*`.
- `glb/dau_mau_makehuman.glb` = phan dau cua nhom `body` (cat o co y = 6.0163 dm; 4242 dinh, 8436 tam giac), sinh bang `_cong_cu_toc/tao_dau_mau.py` (tat dinh), toa do/don vi giu nguyen nhu base.obj.
