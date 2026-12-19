# Nghiên cứu See-through: tách tranh nhân vật anime thành nhiều lớp (2026-12-19)

> Đây là phiên nghiên cứu, chỉ đọc mã. Bản tải nằm ở `xuong/ngoai/see_through/tai_ve/see-through/` (commit `fc4440d`, ngày 2026-11-14). Nguồn, giấy phép và những phần chưa tải được ghi ở `xuong/ngoai/see_through/NGUON.md`. Chưa chạy, chưa cài gì, chưa tải trọng số mô hình nào.

## Tóm tắt (đọc phần này là đủ)

1. **Nó làm gì:** bạn đưa vào MỘT bức tranh nhân vật anime. Nó bóc ra khoảng 20 tấm "giấy bóng kính" chồng lên nhau: tóc mái, tóc sau, mặt, mắt, lông mày, áo, váy, tất, giày, mũ, phụ kiện…
2. Mỗi tấm được vẽ bù phần bị che. Ví dụ: phần tóc sau khuất sau vai, hay phần áo bị cánh tay che, cũng được vẽ ra cho đủ.
3. Nó còn đoán tấm nào nằm trước tấm nào (tóc mái trước mặt, tai sau mặt…), rồi xếp thành một tệp nhiều lớp mở được bằng Photoshop.
4. **Để làm gì:** giúp hoạ sĩ làm hoạt hình 2D kiểu "con rối giấy cắt rời" nhanh hơn. Đây KHÔNG phải công cụ cởi đồ: không có tấm nào là da hay thân trần.
5. **Có an toàn không:** tôi không thấy mã độc, cũng không thấy chỗ nào gửi dữ liệu ra ngoài. Không có MB-Lab, không có đồ của Epic.
6. Có một lưu ý: tranh anime hay vẽ nhân vật trông trẻ, mà máy không phân biệt được tuổi. Vì vậy khi thử chỉ đưa vào ảnh nhân vật người lớn, đúng quy tắc của dự án.
7. **Chạy cần gì:** hai "bộ não" AI tải riêng, tổng khoảng 13,4 GB, cộng khoảng 3,7 GB thư viện. **Đã chạy thật trên máy bạn (cập nhật 2026-12-19):** khoảng **10 phút một ảnh** (597 giây ở độ phân giải 1024). App dùng tới khoảng **10 GB** bộ nhớ card. App dùng thử: `xuong/ngoai/see_through/MO_see_through.cmd`, hướng dẫn trong `DUNG_THU.md`.
8. **Có ích gì cho ta:** app 3D chính (chỉnh dáng người, tóc, xương, xuất tệp) gần như không lấy được gì, vì nó chỉ làm việc trên ảnh phẳng.
9. Chỗ có thể có ích là thí nghiệm "dựng quần áo 3D từ ảnh". Ở đó ta đang cắt nền bằng ngưỡng màu, không biết món nào mặc trong món nào, và phải đoán mặt sau.
10. Nó có thể cho ra đường viền sạch của từng món đồ, vẽ bù phần bị che, và biết áo khoác nằm ngoài áo sơ mi. Nhưng nó học trên tranh anime có người mặc, còn ảnh của ta là ảnh trang phục kiểu khác, nên phải thử mới biết có dùng được không.
11. **Mẹo rẻ đáng mượn, không cần AI:** loang màu ra vùng trong suốt để mép ảnh không bị viền đen (dùng cho ảnh màu quần áo hay ảnh da); chia một món đồ thành lớp gần và lớp xa; tách găng tay hay giày ra bên trái, bên phải.
12. **Không nên học theo:** họ có khá nhiều lỗi nhỏ (ví dụ ảnh không vuông thì chiều ngang và chiều dọc bị đảo); họ không khoá phiên bản bộ não AI, nên bên kia đổi là kết quả của mình đổi theo; họ kèm một phông chữ có bản quyền.
13. **Bạn cần quyết:** có muốn thử chạy thật trên 4 bộ trang phục đang làm không? Việc này cần tải khoảng 15 GB và dựng một môi trường riêng.

---

## Cách đọc ký hiệu trong phần kỹ thuật

| Ký hiệu | Nghĩa |
|---|---|
| **[Kiểm]** | Tôi tự mở mã và thấy đúng ở dòng đó |
| **[Mã]** | Subagent đọc được từ mã; tôi chưa tự mở lại từng dòng (các điểm then chốt đã kiểm lại ngẫu nhiên, đều khớp) |
| **[Báo]** | Lấy từ README, bài báo, trang HuggingFace hay issue, không phải từ mã |
| **[Đoán]** | Suy luận của tôi |
| **[Chưa]** | Chưa kiểm được |

Mọi đường dẫn `tệp:dòng` đều tính từ `xuong/ngoai/see_through/tai_ve/see-through/`. Viết tắt: `iu` = `common/utils/inference_utils.py`.

## 1. Tổng quan, tác giả, mức hoạt động

- **Bài báo:** "See-through: Single-image Layer Decomposition for Anime Characters", ACM SIGGRAPH 2026 Conference Papers; arXiv 2602.03749; DOI 10.1145/3799902.3811209 (`README.md:1-20`, `README.md:297-300`). [Báo]
- **Tác giả:** Jian Lin (GitHub dmMaze, cũng là tác giả BallonsTranslator), Chengze Li (tác giả liên hệ), Haoyun Qin, Kwun Wang Chan, Yanghua Jin, Hanyuan Liu, Stephen Chun Wang Choy, Xueting Liu. Đơn vị: Saint Francis University, UPenn, Spellbrush, Shitagaki Lab. [Báo]
- **Mức hoạt động lúc tải:**
  - 6.294 sao, 541 fork;
  - 49 commit (2026-03-31 → 2026-11-14), 6 người đóng góp;
  - 55 mục gồm 37 issue và 18 PR, chưa có bản phát hành;
  - commit cuối gộp PR #51, sửa để báo lỗi rõ khi mặt nạ đầu rỗng.

  [Báo]
- README nói rõ đây **không phải** công cụ biến ảnh thành mô hình Live2D: nó chỉ cho ra các lớp, không cho lưới biến dạng hay tham số chuyển động (`README.md:239-261`). [Báo]
- **Hệ sinh thái** (`README.md:224-234`): ComfyUI-See-through (991 sao, không ghi giấy phép), StretchyStudio (MIT), Anime2.5DRig (MIT), PNGAL, PachiPakuGen (MIT). Demo có trên HF Space `24yearsold/see-through-demo` (GPU zero-a10g, Gradio) và trên ModelScope. [Báo]

## 2. Công nghệ và phụ thuộc

- **Lõi** (`requirements.txt`, ghim phiên bản ngày 2026-03-24) [Kiểm]:
  - Python 3.12, torch 2.8.0+cu128;
  - diffusers 0.37.0, transformers 5.0.0, accelerate 1.13.0, safetensors 0.7.0;
  - timm ghim theo commit git;
  - scikit-learn (cho KMeans), opencv, scikit-image, kornia, einops;
  - psd-tools 1.14.2 (ghi tệp PSD);
  - PyQt6 6.9.1 (giao diện);
  - lpips và convnext_perceptual_loss (huấn luyện VAE).
- **Các tầng tuỳ chọn** [Kiểm]:
  - `requirements-inference-bnb.txt`: bitsandbytes 0.49.2, cho bản NF4.
  - `requirements-inference-annotators.txt`: detectron2 ghim commit, cần trình biên dịch C++ và `--no-build-isolation`.
  - `requirements-inference-sam2.txt`: sam-2 ghim commit; phải cài sau detectron2 vì hai bên xung đột phiên bản iopath.
  - `requirements-inference-mmdet.txt`: mmcv 2.1, mmdet 3.3; cần CUDA toolkit.
  - `requirements-training-deepspeed.txt`: deepspeed 0.15.4.
- Hai gói cục bộ được cài kiểu `-e`: `common/` và `annotators/`, mỗi gói có `pyproject.toml` riêng. [Kiểm]
- **Lỗ hổng phụ thuộc** [Mã]:
  - Thư viện được ghim phiên bản cẩn thận, nhưng trọng số HuggingFace thì **không** ghim (xem §11).
  - `pywin32` thiếu trong requirements dù giao diện có gọi API Windows.
  - `uvloop` không chạy được trên Windows.

## 3. Bản đồ thư mục

| Thư mục | Số tệp | Dòng Python | Nội dung |
|---|---|---|---|
| `common/` | 165 | 17.104 | Lõi: mô hình LayerDiff3D, VAE trong suốt, Marigold3D, SAM; tiện ích suy luận, IO, PSD; đọc Live2D (`common/live2d/`) |
| `inference/scripts/` | 9 | 3.350 | `inference_psd.py` (đường chính), các bản `_blockswap` và `_quantized`, `parse_live2d.py` và `syn_data.py` (làm dữ liệu), `infer_sam.py`, `infer_lama.py`, `heuristic_partseg.py` |
| `training/` | 39 | 13.945 | Script huấn luyện ba mô hình, cấu hình yaml, cấu hình deepspeed, chuyển mô hình 2D sang "3D", tải lên HF |
| `annotators/` | 37 | 5.913 | Các bộ gán nhãn phụ: LaMa (vá ảnh), lang_sam, animeinsseg, bizarre_tagger, wdv3 tagger, anime_face_detector, gradcam |
| `ui/` | 64 | 9.120 | Ứng dụng PyQt6 để xem và sửa lớp; phái sinh từ BallonsTranslator |
| (gốc) | — | — | README, README_datapipeline, 6 tệp requirements, LICENSE |

Các tệp lớn nhất: `common/modules/layerdiffuse/layerdiff3d.py` 1.875 dòng, `inference/scripts/parse_live2d.py` 1.559, `common/live2d/scrap_model.py` 1.363, `iu` 689. [Kiểm]

## 4. Luồng dữ liệu khi suy luận

Đường chính nằm ở `inference/scripts/inference_psd.py:40-58`. [Kiểm]

**Bước 1: `apply_layerdiff` (`iu:29`)**
1. Ảnh vào được đệm cho vuông rồi đổi cỡ về 1280 (`--resolution 1280`, `inference_psd.py:30`).
2. **Lượt "thân"** sinh 13 khung (`iu:124`, `group_index=0`): front hair, back hair, head, neck, neckwear, topwear, handwear, bottomwear, legwear, footwear, tail, wings, objects.
3. Lớp `head` của lượt thân được dùng làm khung để cắt vùng đầu từ ảnh gốc (`iu:152-178`). Phần cắt được đệm vuông lại.
4. **Lượt "đầu"** sinh 11 khung (`iu:143`, `group_index=1`, `iu:184-194`): headwear, face, irides, eyebrow, eyewhite, eyelash, eyewear, ears, earwear, nose, mouth.
5. Các lớp đầu được dán ngược về toạ độ ảnh gốc (`iu:195-206`).
6. Nếu mặt nạ đầu rỗng hoặc vùng cắt nằm ngoài ảnh thì báo lỗi rõ ràng (`iu:145-150`, `iu:163-176`).

Tổng cộng có 24 khung (13 + 11; `head` chỉ là lớp trung gian). Danh sách nhãn chính thức V3 có 23 nhãn (`common/live2d/scrap_model.py:22-43`). [Kiểm]

**Bước 2: `apply_marigold` (`iu:215`)**

Sinh ảnh độ sâu cho từng lớp và cho ảnh gốc, ở độ phân giải 768 (`--resolution_depth 768`). [Kiểm]

**Bước 3: `further_extr` (`iu:462`)**
- Tách trái/phải cho handwear, mắt và tai (`iu:502-510`). Mặc định **tắt**, chỉ bật bằng `--tblr_split`.
- Với mũi và miệng: lấy lại màu từ ảnh gốc, chỉ giữ độ trong suốt mà mô hình sinh ra (`iu:532-538`).
- Gán mỗi lớp một số độ sâu (`iu:368-378`), áp luật kẹp quanh mặt (`iu:553-560`).
- Sắp các lớp theo độ sâu rồi ghi ra ba tệp: `.psd`, `_depth.psd` và `.psd.json` (`iu:574-587`, `common/utils/io_utils.py:498-519`).

[Kiểm]

```
ảnh ─► đệm vuông 1280 ─► LayerDiff3D lượt thân (13 khung) ─► cắt đầu ─► LayerDiff3D lượt đầu (11 khung)
                                                     │
                       Marigold3D 768 (các lớp + ảnh gốc) ─► ảnh độ sâu từng lớp
                                                     │
        trung vị độ sâu ─► luật quanh mặt ─► (tuỳ chọn) tách trái/phải ─► sắp xếp ─► PSD
```

## 5. Thuật toán ở mức hàm

### 5.1 LayerDiff3D: sinh mọi lớp trong một lần

- **Mô hình gốc:** UNet SDXL của `cagliostrolab/animagine-xl-4.0` (`training/configs/test_layerdiff.yaml:3`, `training/configs/test_layerdiff3d.yaml:6`, `training/scripts/save_ckpt.py:37`), cộng thêm trọng số attention của LayerDiffuse. [Kiểm phần Animagine; Mã phần LayerDiffuse]
- **Chữ "3D" ở đây** là thêm một chiều *khung*, mỗi khung là một lớp. Nó không phải hình học 3D. Mỗi khung là một nhãn, và prompt chính là tên nhãn (`iu:124`, `iu:143`). [Kiểm]
- **Chú ý chéo giữa các khung** (`common/modules/layerdiffuse/transformer3d.py:100-125`) [Kiểm]:
  - Dữ liệu được đổi hình từ (B·F, L, C) sang (B·L, F, C), rồi self-attention chạy dọc theo khung tại cùng một vị trí điểm ảnh.
  - Nhờ vậy, lớp "áo" biết lớp "tóc" đang vẽ gì ở cùng chỗ đó.
- **Vị trí chèn khối:** cách một khối chèn một lần khi số tầng ≥ 3 (`transformer3d.py:296-312`). [Kiểm]
- **Khởi tạo bằng 0:** các khối mới bắt đầu từ trọng số 0 (`layerdiff3d.py:999-1004`, `zero_module`). Lúc mới bắt đầu, mô hình vì thế chạy y như bản 2D gốc. [Kiểm]
- **Các khối UNet và điểm vào:** `UNetMidBlockCrossFrameAttn` (`layerdiff3d.py:76`), `CrossFrameAttnUpBlock` (`:210`), `CrossFrameAttnDownBlock` (`:362`). `GroupEmbedding` (`:533`) cho mô hình biết đang ở lượt thân hay lượt đầu. Forward chính ở `:1559`. [Kiểm vị trí; Mã nội dung]
- **Đầu vào 8 kênh:** 4 kênh nhiễu + 4 kênh latent của ảnh gốc. [Mã]
- **Nhiễu khởi đầu dùng chung cho mọi khung** (`common/modules/layerdiffuse/diffusers_kdiffusion_sdxl.py:391`, `.expand(-1, num_frames, ...)`). [Kiểm] Lý do có lẽ là để các lớp ăn khớp bố cục với nhau. [Đoán]
- **Bộ lấy mẫu:** DPM++ 2M SDE, 30 bước, guidance 1.0 (không dùng CFG), seed 42. Cấu hình scheduler ưu tiên đọc từ checkpoint; nếu không có thì lấy từ `frankjoshua/juggernautXL_version6Rundiffusion` (`diffusers_kdiffusion_sdxl.py:120-140`). [Kiểm]

### 5.2 VAE trong suốt

- Làm theo kiểu LayerDiffuse: một bộ mã hoá "offset" cộng một UNet1024 để giải mã ra RGBA. [Mã]
- Độ trong suốt đầu ra bị nhân với độ trong suốt của ảnh vào (`common/modules/layerdiffuse/vae.py:253`). Vì vậy không lớp nào tràn ra ngoài hình nhân vật. [Kiểm]
- Bước tăng cường lúc suy luận (TTA) bị tắt bằng một lệnh `break` ở `vae.py:229`. [Kiểm]

### 5.3 Marigold3D: độ sâu giả

- **Mô hình gốc:** `prs-eth/marigold-depth-v1-1`, nền SD 2.x (cross-attention 1024). README ghi "SD1.5" là sai. [Mã]
- **Đầu vào:** 20 khung, gồm 19 khe theo nhãn V2 cộng ảnh gốc; mỗi khung 12 kênh. [Mã]
- **"Độ sâu" ở đây là thứ tự chồng lớp**, học từ thứ tự vẽ của mô hình Live2D, không phải khoảng cách tính bằng mét. Quy ước: 1 = xa, 0 = gần. [Mã + Báo]

### 5.4 Hậu xử lý không dùng học máy (phần đáng đọc nhất với ta)

**a) Một số độ sâu cho cả lớp**
- `save_part` lấy trung vị độ sâu trên các điểm có alpha > 10 (`iu:368-378`).
- PSD được sắp theo số này, giảm dần (`iu:574-587`).

[Kiểm]

**b) Luật kẹp quanh mặt** (`iu:553-560`) [Kiểm]
- Mũi, miệng, mắt luôn nằm trước mặt (độ sâu của mặt − 0,001).
- Tai luôn nằm sau mặt (độ sâu của mặt + 0,001).
- **Lỗi:** luật dùng tên nhãn cũ (`eyes`, `earr`, `earl`). Tên đó không khớp nhãn V3 (`irides`, `eyelash`, `ears-r`/`ears-l`…). Với V3, chỉ `nose`, `mouth` và `ears` (khi không tách trái/phải) thật sự được kẹp.

**c) Tách trái/phải** (`part_lr_split`, `iu:433-453`) [Kiểm]
- Tìm các mảng liền nhau (thành phần liên thông 8 hướng).
- Lấy 2 mảng lớn nhất (bỏ nền), rồi chia trái/phải theo tâm khung bao (`label_lr_split`, `iu:353`).
- Mảng thứ 3 trở đi bị bỏ mất.

**d) Tách một lớp thành gần/xa rồi vẽ bù** (`cluster_inpaint_part`, `common/utils/torchcv.py:56-159`) [Kiểm]
1. Chuẩn hoá độ sâu trong mặt nạ về 0–255.
2. Chạy KMeans k=2 trên độ sâu (dữ liệu 1 chiều), lấy mẫu tối đa 2.000 điểm (`torchcv.py:63-77`).
3. Cụm gần giữ nguyên. Chỗ cụm gần che lên lớp xa thì được vá bằng LaMa.
4. **Mẹo hay** (`torchcv.py:109-131`): LaMa chỉ vá được ảnh màu, không vá được độ trong suốt. Nên trước khi vá, họ trộn ảnh lên một nền tương phản (trắng nếu ảnh tối, đen nếu ảnh sáng). Vá xong, họ suy ra độ trong suốt mới từ khoảng cách màu tới nền đó. Một lần vá ảnh màu vì thế cho ra luôn cả độ trong suốt.

Hai điểm cần biết:
- **Lỗi lấy mẫu:** điều kiện lấy mẫu dùng `len(d)` (tức là chiều cao ảnh) thay vì số mẫu (`torchcv.py:72-75`). Kết quả là chỉ bốc mẫu trong h điểm đầu tiên, nên mẫu lệch về phía trên của mặt nạ.
- **Mã chết:** trong luồng V3 mặc định, chỗ gọi hàm này cho nhãn `hair` (`iu:520-528`) không bao giờ chạy, vì V3 không còn nhãn `hair` (đã tách thành front hair / back hair). Hàm này chỉ còn được giao diện gọi qua `seg_wdepth` / `seg_wdepth_psd` (`iu:606-650`).

**e) Loang màu ra vùng trong suốt** (`build_alpha_pyramid_torch` và `pad_rgb_torch`, `torchcv.py:7-53`)
- Cách làm: dựng kim tự tháp ảnh, mỗi tầng nhỏ đi 1,2 lần, màu nhân với alpha. Rồi đi từ tầng nhỏ nhất lên: chỗ trong suốt ở tầng trên được lấp bằng màu nội suy từ tầng dưới.
- Kết quả: màu "loang" ra vùng trong suốt, nên khi thu nhỏ hay lọc ảnh, mép không bị viền đen.
- Chú thích trong mã ghi đây là đoạn của lvmin, tác giả LayerDiffuse (`torchcv.py:28`). [Kiểm]
- **Lỗi:** hàm truyền kích thước theo thứ tự (rộng, cao), trong khi `interpolate` cần (cao, rộng) (`torchcv.py:19`, `torchcv.py:46`). Vì vậy hàm chỉ đúng với ảnh vuông. Luồng của họ luôn đệm ảnh cho vuông nên lỗi không lộ ra. [Kiểm]

### 5.5 Làm dữ liệu huấn luyện từ mô hình Live2D

- **Đọc mô hình Live2D:** `common/live2d/scrap_model.py`. Bảng nhãn V1/V2/V3 nằm ở dòng 22-43, bảng đổi tên ở 45-49. V1 có nhãn `skin` và `beard`; V2 bỏ hai nhãn này; V3 hiện có 23 nhãn. [Kiểm]
- **Tách từng mảnh vẽ:** dùng CubismPartExtr (C++, cần Cubism SDK for Native là phần mềm độc quyền), theo `README.md:202-206`. [Báo]
- **Gán nhãn:** kết hợp SAM-HQ phân 19 lớp, luật theo tên mảnh vẽ, và bỏ phiếu theo thư mục cha (`inference/scripts/parse_live2d.py`). [Mã]
- **Tóc trước / tóc sau** (`parse_live2d.py:170-182`) [Kiểm]:
  - Mốc là mảnh mặt vẽ sau cùng; chỉ số của mảnh mặt được kẹp không vượt quá chỉ số nhỏ nhất của mũi và miệng.
  - Mảnh tóc nào vẽ sau mốc đó là tóc trước; còn lại là tóc sau.
- **Thứ hạng chồng lớp** (`inference/scripts/syn_data.py:533-546`) [Kiểm]:
  - Đi lần lượt theo thứ tự vẽ.
  - Mảnh nào chồng lên vùng đang gom thì tăng hạng lên 1 và bắt đầu gom vùng mới. Mảnh không chồng thì gộp vào hạng hiện tại.
  - Nếu quá 255 hạng thì chuyển sang số 16 bit.
  - Đây chính là "độ sâu" dùng để dạy Marigold3D.
- **Ghép dữ liệu:** `syn_data` ghép mảnh lên nền ngẫu nhiên, khớp màu với xác suất 35%. [Mã]
- **Lỗi đặt sai dấu ngoặc:** `score_list[VALID_BODY_PARTS_V2.index('footwear') > 0.5]` (`parse_live2d.py:462`). Mã so sánh chỉ số với 0,5 trước, rồi dùng kết quả đúng/sai làm chỉ số. [Kiểm]

## 6. Huấn luyện

Phần này do subagent đọc từ mã. Tôi chưa tự mở lại từng dòng. [Mã]

- **Ba mô hình huấn luyện riêng:**
  - VAE trong suốt;
  - LayerDiff3D, chuyển từ bản 2D bằng `training/scripts/cvt_layerdiff2d_to_3d.py`;
  - Marigold3D, chuyển bằng `cvt_marigold2d_to_3d.py`.
- **Cách chạy:** DeepSpeed, bf16, trên 8×H200 (`README.md:219-221`). [Báo]
- **Lỗi và chỗ dở:**
  - `training/scripts/ckpt.py` là tệp rỗng.
  - `training/train/dataset_layerdiff.py:75-118` gây NameError; dòng 379-390 có `raise` nằm trong khối `except`.
  - Độ sâu 16 bit vẫn bị trừ kiểu `255 -` (khoảng dòng 97 của tệp dataset độ sâu), sai khi số hạng > 255.
  - `training/train/train_layerdiff3d.py:819-820`: `init_weights()` đưa trọng số về 0 cả khi đang huấn luyện tiếp từ checkpoint.
  - `train_layerdiff3d.py:1207-1208`: dùng EMA khi biến chưa được định nghĩa.
  - `page_alpha` gây NameError khi không có ảnh toàn trang.
  - `save_ckpt.py:221` dùng `lstrip` (cắt theo tập ký tự chứ không theo tiền tố).
  - `training/configs/test_partseg.yaml` có khoá bị trùng.
- **Lệch giữa tài liệu và mã:**
  - README ghi ZeRO-2, nhưng `training/configs/ddp_bf16.json` đặt stage 1.
  - README ghi nền "SD1.5", nhưng thật ra là SD 2.x.

## 7. Dữ liệu và tài sản

- **Dữ liệu huấn luyện:** 9.102 mô hình Live2D (7.404 huấn luyện / 851 kiểm định / 847 thử), lấy từ ArtStation, Booth và DeviantArt. Dữ liệu **không được công bố**, và bài báo không nói giấy phép của nó. [Báo, bài báo §3.2]
- **Tài sản có sẵn trong repo:**
  - Ảnh mẫu `common/assets/test_image*.png`, `representative.jpg`, `ui/test_screenshots/*.png`: **chưa mở, chưa xem**. README có ghi bản quyền Tohoku Zunko Project cho ảnh minh hoạ. [Báo]
  - Phông `common/assets/arial.ttf` thuộc bản quyền Monotype. Chỉ dùng để vẽ ảnh gỡ lỗi (`common/utils/visualize.py:352`, `:370`). [Kiểm]
  - Biểu tượng `common/assets/icons/*` mượn từ BallonsTranslator, không ghi giấy phép riêng. [Mã]
  - Từ điển thẻ Danbooru → bộ phận:
    - `common/assets/bodytags_v3.json`: 23 khoá, 2.195 thẻ.
    - `common/assets/tagcluster_bodypart_v2.json`: 19 khoá, 2.403 thẻ. Đây là tệp mã thật sự đọc (`parse_live2d.py:1513`, `syn_data.py:425`, `training/scripts/data_pipeline.py:1588`).

    [Kiểm vị trí; Mã số đếm]
- **Trọng số và dữ liệu chưa tải:** liệt kê đủ ở `NGUON.md`. Gồm LayerDiff3D 10,16 GB, Marigold 3,28 GB, SAM bộ phận 1,29 GB, LaMa anime khoảng 0,2 GB, các bản NF4, và bộ nền `24yearsold/anime_segmentation_bg`. [Báo, số liệu từ API HuggingFace]

## 8. Yêu cầu máy và cách chạy

Phần dưới lấy từ tài liệu. **Cập nhật 2026-12-19: đã chạy thật**, số đo ở gạch đầu dòng cuối.

- **Bộ nhớ card đồ hoạ** (`README.md:159-199`) [Báo]:
  - 12–16 GB ở độ phân giải 1280;
  - khoảng 10 GB nếu bật `--group_offload`;
  - khoảng 8 GB với bản NF4 hoặc blockswap.
- **Thời gian:** khoảng 74 giây mỗi ảnh 1024², cộng 10 giây cho độ sâu, trên RTX 4090. [Báo, bài báo]
- **Lệnh chạy** theo tham số ở `inference_psd.py:20-40` (chỉ ghi lại, chưa chạy):
  `python inference/scripts/inference_psd.py --srcp <ảnh> --save_to_psd [--group_offload] [--resolution 1024]`
- **Trên Windows:**
  - Issue #52: chạy với card 12 GB trên Windows. Issue #11: bản NF4 sập trên Windows. [Báo]
  - detectron2, mmcv, sam2 khó cài; nhưng chúng chỉ cần cho các bộ gán nhãn, không cần cho đường suy luận chính. [Mã + Đoán]
- **Máy ta, đo thật 2026-12-19** [Kiểm]. RTX 4060 Ti 16 GB, driver 616.92, torch 2.8.0+cu128. Ảnh `Mai_ao_thun` 500×750, độ phân giải 1024, `--group_offload`, 30 nhịp. Số liệu trong `xuong/ngoai/see_through/ket_qua_thu/Mai_ao_thun/do_dac.json`.
  - **Thời gian: 596,6 giây (≈ 10 phút) cho một ảnh, kể cả nạp mô hình.**
    - Tách lớp (2 lượt LayerDiff: thân + đầu): 551,9 giây, khoảng 7,7–8,5 giây mỗi nhịp.
    - Độ sâu Marigold: 40,9 giây.
    - Ghép PSD: 3,6 giây.
    - Như vậy chậm khoảng 7 lần so với số 84 giây trên 4090. Lý do một phần là `--group_offload` chuyển mô hình qua lại giữa RAM và card. [Đoán]
  - **Bộ nhớ card lúc đỉnh:**
    - torch giữ 10.216 MB (cấp phát 9.868 MB) ở bước tách lớp, 9.024 MB ở bước độ sâu.
    - Cả card đo bằng nvidia-smi: 15.338 / 16.380 MB, trong đó 5.204 MB là của các app khác đang mở.
    - Vì vậy nên tắt bớt app dùng card trước khi chạy.
  - **Kết quả:** 17 lớp; ảnh ghép lại gần như trùng ảnh gốc.
    - Tách đúng: tóc trước, tóc sau, áo, quần soóc, giày, mặt, mắt, mũi, miệng, tai.
    - Gán nhầm: tay trần vào `handwear`, chân trần cùng tất vào `legwear` (mô hình không có lớp da).
    - Bịa thêm ở lớp bị che: kính (`eyewear`, `eyelash`) và kẹp tóc (`headwear`), dù ảnh gốc không có.
  - Ảnh không có đầu (bộ đồ trên ma-nơ-canh WIN-0055) báo lỗi `generated head mask is empty` ở lượt thân → đầu.

## 9. Test, tài liệu, issue

- **Test:** không có test tự động thật. `training/tests/` chỉ là các lệnh vẽ hình để xem bằng mắt, không có `assert`. `ui/test_tier_a_imports.py` chỉ thử import. [Mã]
- **Tài liệu:** `README.md` dài và kỹ; có thêm `README_datapipeline.md` và `annotators/README.md`. [Kiểm]
- **Issue đáng chú ý** [Báo]:
  - #43: hỏi giấy phép trọng số.
  - #8: hỏi có phải Image-to-Live2D không.
  - #25, #53: độ sâu ra NaN làm đảo thứ tự lớp. Có thể do lấy trung vị trên tập rỗng: `np.median(...)` ở `iu:329` khi mọi điểm của lớp đều bị che. [Kiểm dòng; Đoán quan hệ nhân quả]
  - #2: dùng cho ảnh người thật.
  - #14: lỗi handwear.
  - #50: mất phụ kiện.
  - #52, #11: chạy trên Windows.
  - #46, #48: `save_psd` đảo (cao, rộng).
  - Không có issue nào về nội dung người lớn.

## 10. Điểm mạnh, điểm yếu, chỗ dở dang

**Điểm mạnh** [Đoán, dựa trên mã đã đọc]
- Sinh mọi lớp trong một lần, với chú ý chéo giữa các lớp, nên các lớp khớp nhau. Làm từng lớp riêng thì khó được như vậy.
- Khởi tạo khối mới bằng 0 nên tận dụng được trọn mô hình 2D có sẵn; chỉ cần dạy thêm phần mới.
- "Độ sâu" học từ thứ tự vẽ, nên không cần dữ liệu độ sâu thật.
- Thư viện được ghim phiên bản. Có sẵn bản NF4 và blockswap cho máy yếu.
- Phần hậu xử lý ngắn, dễ đọc, dễ viết lại.

**Lỗi đã thấy**

| Lỗi | Vị trí | Hậu quả | Nguồn |
|---|---|---|---|
| `boundingRect` trả về (x, y, rộng, cao) nhưng mã gán `h, w = xyxy[2:]` | `common/utils/io_utils.py:549` | Lớp PSD sai kích thước khi vùng không vuông (issue #46/#48) | [Kiểm] |
| `PSDImage.new(..., size=(h, w))` | `io_utils.py:498-519` | Chỉ đúng với ảnh vuông | [Kiểm] |
| Lọc lớp rỗng bằng `mask[:-p_test, :-p_test]` | `io_utils.py:542` | Lớp chỉ nằm ở dải đáy hoặc mép phải (khoảng 10%) bị coi là rỗng và bị bỏ | [Kiểm] |
| Luật kẹp quanh mặt dùng tên nhãn cũ | `iu:553-560` | Mắt và tai (khi đã tách trái/phải) ở V3 không được kẹp | [Kiểm] |
| Tách trái/phải chỉ giữ 2 mảng | `iu:433-453` | Mảng thứ 3 trở đi bị mất | [Kiểm] |
| Lấy trung vị trên tập rỗng | `iu:329` | Độ sâu ra NaN, thứ tự lớp sai (issue #25/#53) | [Kiểm dòng; Đoán liên hệ] |
| Lấy mẫu KMeans dùng `len(d)` | `torchcv.py:72-75` | Mẫu lệch về phía trên của mặt nạ | [Kiểm] |
| Đổi chỗ (rộng, cao) trong `interpolate` | `torchcv.py:19`, `:46` | Hàm loang màu chỉ đúng với ảnh vuông | [Kiểm] |
| Sai dấu ngoặc ở nhãn footwear | `parse_live2d.py:462` | Điểm footwear bị đọc sai chỉ số | [Kiểm] |
| TTA bị tắt bằng `break` | `vae.py:229` | Phần mã phía sau không bao giờ chạy | [Kiểm] |
| Các lỗi huấn luyện ở §6 | `training/…` | Huấn luyện tiếp từ checkpoint bị hỏng; một số nhánh sập | [Mã] |

**Chỗ dở dang:**
- Mã V2 không còn được gọi (`iu:478-499`, `iu:522-527`).
- `inference_psd_quantized.py` chép lại logic thay vì dùng chung.
- `training/scripts/ckpt.py` rỗng.
- Không có test thật.

[Mã]

## 11. An toàn và cờ đỏ

| Cờ đỏ cần soát | Kết quả |
|---|---|
| MB-Lab | Không thấy [Mã] |
| Tệp của Epic / MetaHuman | Không thấy [Mã] |
| Mô hình học sinh / vị thành niên | Không có nhãn hay dữ liệu kiểu đó. Từ điển thẻ chỉ có vài thẻ thời trang có chữ "lolita" / "school" (ví dụ băng đô, mũ). Tranh anime hay vẽ nhân vật trông trẻ và mô hình không phân loại tuổi, nên quy tắc chỉ dùng người lớn phải áp ở **bước chọn ảnh vào**. [Mã + Đoán] |
| Mục đích cởi đồ / tạo ảnh khoả thân | **Không.** V3 không có lớp da hay thân (V1 từng có `skin`, V2 đã bỏ; `scrap_model.py:22-43`). Tìm `nsfw`, `nude`… trong mã: không có kết quả. Từ điển thẻ có một số thẻ đồ lót và vài thẻ gợi dục; chúng chỉ dùng để xếp thẻ vào nhóm quần áo. Tôi không liệt kê ở đây. [Kiểm + Mã] |
| Mã độc: tải và chạy tệp lạ, gửi dữ liệu ra ngoài, khoá API ghi cứng, tệp thực thi không mã nguồn | Không thấy. Không có gửi dữ liệu thống kê, không có khoá ghi cứng, không có tệp nhị phân thực thi (`git ls-files`, quét đuôi tệp). [Mã] |

**Những chỗ cần lưu ý** (không phải mã độc) [Mã]:
- **Trọng số không ghim** phiên bản hay mã băm, và nằm trên tài khoản HuggingFace cá nhân (`24yearsold`, `dreMaz`). Marigold đã từng bị chuyển chỗ sang `layerdifforg`. Ngoài ra LPIPS cũng tải từ `24yearsold/lpip` (`training/train/loss_vae.py:93`), và `24yearsold/metricdepth3d_tmp` (`training/train/train_marigold3d.py:633`).
- **Nạp tệp kiểu pickle:**
  - `torch.load` không có `weights_only` ở `common/modules/sam/build_sam.py:97`, `:167`;
  - `pickle.load` ở `training/scripts/data_pipeline.py:1867-1870`.

  Nạp tệp lạ theo cách này có thể chạy mã tuỳ ý.
- `trust_remote_code=True` chỉ có ở nhánh nạp từ máy (`annotators/lang_sam/models/gdino.py:21`, `:27`).
- **Giao diện:**
  - `shell=True` dùng để mở Explorer (`ui/ui/mainwindow.py:317`, `:320`, `:639`, `:642`);
  - `os.execv` để tự khởi động lại (`ui/ui/launch.py:23`);
  - hàm `setScreenCaptureEnabled` (ẩn cửa sổ khỏi ảnh chụp màn hình) có ở `ui/ui/framelesswindow/win32_utils.py:434-443` nhưng không ai gọi.
- **Mã không ai gọi:** `common/utils/package.py` có hàm tự `pip install`, nhưng chỉ được import trong `ui/test_tier_a_imports.py:73`.
- **`training/scripts/hf.py`:** tải kết quả lên HuggingFace, chỉ khi người dùng tự chạy huấn luyện. Không có token ghi cứng, nhưng có vòng lặp thử lại không giới hạn.

## 12. Giấy phép

| Phần | Giấy phép | Nguồn |
|---|---|---|
| Mã nguồn repo | Apache-2.0 (`LICENSE`, sha256 ở NGUON.md) | [Kiểm] |
| Trọng số LayerDiff3D, Marigold3D | Thẻ HF ghi "openrail++". Mô hình gốc: Animagine XL 4.0 / SDXL theo OpenRAIL++-M, LayerDiffuse theo OpenRAIL-M, VAE fp16-fix theo MIT. Các giấy phép OpenRAIL có danh sách cách dùng bị cấm | [Báo] |
| SAM bộ phận `24yearsold/l2d_sam_iter2` | apache-2.0 | [Báo] |
| Bài báo trên arXiv | CC BY-NC-SA 4.0 | [Báo] |
| Phông `arial.ttf` | Độc quyền (Monotype), **không chép** | [Kiểm] |
| Giao diện | Phái sinh BallonsTranslator và PyQt-Frameless-Window, không ghi giấy phép. BallonsTranslator có lẽ là GPL-3.0 | [Mã + Đoán] |
| HF Space demo | Thẻ ghi MIT | [Báo] |
| Cubism SDK (chỉ cần để làm dữ liệu) | Độc quyền; doanh nghiệp có doanh thu từ 10 triệu yên/năm phải ký hợp đồng. Repo không kèm SDK | [Báo] |
| Dữ liệu huấn luyện | Không công bố, không nêu giấy phép | [Báo] |

Theo quy ước của dự án (tài sản chỉ dùng cá nhân, không lọc theo giấy phép, nhưng vẫn ghi nguồn), không có gì chặn việc dùng thử. [Đoán]

## 13. Đối chiếu với dự án ta

**Tình hình phía ta** (đọc từ `xuong/ke_hoach/CHECKLIST.md`, `xuong/ke_hoach/bao_cao/doi_chieu_charmorph_2026-12-16.md`, docstring `thi_nghiem/anh_sang_3d/chay/*.py` và ghi chú phiên anh_sang_3d) [Mã]:

- **App xuong:**
  - 709 morph;
  - da mới có màu thủ tục, chưa có ảnh da (DA-7.x đang chờ);
  - 7 kiểu tóc; VRM xuất ra thiếu springBone (XUAT-9.1/9.2);
  - giao diện gắn cứng 2 bộ đồ, chưa ẩn phần thân nằm dưới áo (VAI-4.1/4.2);
  - mặt thiếu xương hàm và mắt (MAT-11.2).
- **`thi_nghiem/anh_sang_3d`:**
  - **Đầu vào:** ảnh trang phục **không có người**, lấy từ RuiC-PoseAtlas (`nguon_ngoai/RuiC-PoseAtlas/costume/img/*.webp`). Không phải tranh anime.
  - **Luồng hiện tại:**
    1. Tách nền bằng ngưỡng (`dung.py:19-33`, `mat_na.py:1-7`).
    2. Dựng 3D bằng Hunyuan3D-2mini.
    3. Khớp lên thân (`khop_*`).
    4. Tô màu bằng Hunyuan paint. Mặt sau là phỏng đoán: với bộ SWM, 54–65% texel ở lưng không được tô.
    5. Xuất `_mac5.glb`.
  - **Điểm đau:**
    - chưa có khái niệm lớp trong/ngoài;
    - khó tách phụ kiện;
    - phải vẽ bù mặt sau.

### 13.1 Đáng mượn

| # | Cái gì | Ở đâu | Mảng ta được lợi | Công ước lượng | Ghi chú |
|---|---|---|---|---|---|
| 1 | Loang màu ra vùng trong suốt bằng kim tự tháp | `torchcv.py:7-53` | anh_sang_3d: đệm mép các mảnh UV trước khi thu nhỏ ảnh màu (bước ghép nền). DA-7.2: ảnh da không bị viền ở mipmap | Python/numpy 40–60 dòng (nửa ngày); Rust 80–120 dòng (1 ngày) | Viết lại, không chép. Đây là mẹo "push-pull" quen thuộc. Nhớ dùng đúng thứ tự (cao, rộng) để chạy được cả ảnh không vuông. [Đoán về lợi ích] |
| 2 | Tách một mặt nạ thành lớp gần/xa theo độ sâu | `torchcv.py:56-159` | anh_sang_3d: một mặt nạ chứa hai món (áo khoác mở bên ngoài áo trong) thì tách ra trước khi dựng 3D | Khoảng 1 ngày, nếu đã có ảnh độ sâu (Depth Anything hoặc độ sâu từ lưới Hunyuan) | **Tối ưu:** thay KMeans bằng ngưỡng Otsu trên biểu đồ 256 ô. Dữ liệu 1 chiều, k=2 thì hai cách cho kết quả gần như nhau. Otsu tất định, chạy O(n), không cần lấy mẫu ngẫu nhiên, nên tránh luôn lỗi lấy mẫu của họ. [Đoán] |
| 3 | Vá cả độ trong suốt nhờ trộn lên nền tương phản | `torchcv.py:109-131` | anh_sang_3d: vá phần lớp xa bị lớp gần che | Đi kèm mục 2, thêm nửa ngày | Cần một bộ vá ảnh. Có thể dùng `cv2.inpaint` có sẵn trước, LaMa sau. [Đoán] |
| 4 | Tách trái/phải bằng các mảng liền nhau | `iu:433-453` | anh_sang_3d: tách giày, găng, tất trái/phải trước bước khớp giày | Khoảng 30 dòng Python với OpenCV; khoảng 80 dòng Rust (union-find) | Sửa thêm chỗ của họ: mảng thứ 3 trở đi thì gộp vào bên có tâm gần hơn, thay vì bỏ. [Đoán] |
| 5 | Thứ hạng chồng lớp theo thứ tự (ý tưởng) | `syn_data.py:533-546` | VAI-4.x / `khop_bien`: xếp thứ tự trong/ngoài cho nhiều món đồ 3D. Đi từ thân ra ngoài; món nào chồng lên món đã xếp thì lên một bậc | 1–2 ngày, mới là ý tưởng, chưa thiết kế | [Đoán] |
| 6 | Đo tự động trước, rồi áp vài luật chắc chắn | `iu:553-560` | Thứ tự lớp đồ, ví dụ tất luôn trong giày, áo trong luôn trong áo khoác | Vài giờ | Rút luôn bài học từ lỗi của họ: luật phải dùng đúng tên nhãn hiện hành, và nên có test chặn tên lạ. [Đoán] |
| 7 | Bộ 23 nhãn bộ phận | `scrap_model.py:22-43` | `quan_ao/_phan_loai`: khung tên nhóm topwear / bottomwear / legwear / footwear / handwear / neckwear / headwear / earwear / eyewear | 1–2 giờ đối chiếu | Chỉ là tài liệu tham khảo |
| 8 | Từ điển thẻ → nhóm đồ (2.403 thẻ) | `common/assets/tagcluster_bodypart_v2.json` | `quan_ao`: phân loại món đồ theo tên tiếng Anh | Nửa ngày, gồm cả việc lọc | Phải lọc bỏ các thẻ không phù hợp. Repo để Apache-2.0, nhưng thẻ có gốc Danbooru [Đoán] |
| 9 | Chạy chính mô hình như một công cụ ngoài | Toàn bộ luồng ở §4 | anh_sang_3d: đường viền sạch từng món, vẽ bù phần bị che, thứ tự lớp | Dựng môi trường 0,5–1 ngày (tải khoảng 15 GB); thử 4 bộ nửa ngày; cầu nối đọc lớp PNG/PSD vào `khop_*` khoảng 1 ngày | **Chưa biết có ăn không:** mô hình học trên tranh anime có người mặc, còn ảnh của ta chỉ có đồ. [Chưa] |
| 10 | Nhiễu chung, chú ý chéo giữa các lớp, khởi tạo bằng 0 | `diffusers_kdiffusion_sdxl.py:391`, `transformer3d.py:100-125`, `layerdiff3d.py:999-1004` | Chỉ để tham khảo, nếu sau này ta tự huấn luyện mô hình | — | — |

Nếu muốn có một bộ Rust gồm mọi phần không dùng học máy (mục 1–4, kèm sắp lớp), subagent ước khoảng 600–800 dòng. Ghi tệp PSD tính riêng, khoảng 250–350 dòng; ta chưa cần PSD. [Mã + Đoán]

### 13.2 Phần KHÔNG giúp được gì

Morph, xương, mô phỏng XPBD, xuất GLB/VRM, tóc 3D, da (họ không có lớp da), PSD/Live2D (không có trong kế hoạch của ta). [Đoán]

### 13.3 Không nên bắt chước

- **Gán một số độ sâu duy nhất cho cả lớp.** Cách này mất trường hợp xen kẽ: một lọn tóc vừa nằm trước vai trái vừa nằm sau vai phải. Ta làm 3D thì nên đo theo từng điểm. (`iu:368-378`)
- **Không ghim phiên bản trọng số**, lại để trọng số trên tài khoản cá nhân. Nếu dùng, ta phải tự ghi revision và sha256 vào `NGUON.md`.
- **Tệp quá dài** (1.500–1.900 dòng), trái quy ước của ta (≤ 200–300 dòng mỗi tệp).
- **Các lỗi ở §10:** đảo (cao, rộng), bỏ 10% mép ảnh, luật dùng tên nhãn cũ, bỏ mảng thứ 3.
- **Để lại mã chết,** và tắt một tính năng bằng `break` thay vì bằng cờ.
- **Kèm phông độc quyền,** và làm giao diện phái sinh mà không ghi giấy phép.
- **Nạp tệp bằng `torch.load` không có `weights_only`.** Nếu chạy, chỉ nạp `.safetensors` hoặc tệp đã kiểm sha256.
- **Dựa vào detectron2/mmcv,** hai thư viện rất khó cài trên Windows.

### 13.4 Rủi ro

- **Lệch miền:** mô hình học trên tranh anime có người mặc, còn ảnh anh_sang_3d là ảnh trang phục không người. Có thể nó nhận sai nhóm đồ, hoặc tự "vẽ thêm" bộ phận cơ thể không có trong ảnh. [Đoán; Chưa]
- **Xung đột môi trường:** họ cần torch 2.8 / diffusers 0.37 / transformers 5.0. Rất có thể khác phiên bản của môi trường Hunyuan3D, nên cần môi trường Python riêng. [Đoán; Chưa kiểm môi trường Hunyuan]
- **Card đồ hoạ 16 GB là sát giới hạn:** không chạy cùng lúc với Hunyuan3D hay với app đang mở.
- **Giấy phép OpenRAIL có điều khoản cấm một số cách dùng.** Dùng cá nhân thì ổn theo quy ước, nhưng vẫn phải ghi nguồn. [Đoán]
- **Nội dung:** tranh anime hay vẽ nhân vật trông trẻ; từ điển thẻ có thẻ gợi dục. Chỉ dùng ảnh người lớn, và nếu mượn từ điển thì phải lọc.
- **Nguồn gốc dữ liệu:** dữ liệu huấn luyện là mô hình Live2D của người khác và không được công bố. Đây là rủi ro đạo đức và pháp lý của bản thân mô hình. Nó không chặn việc thử cá nhân, nhưng nên biết. [Đoán]

## 14. Việc bạn cần quyết

1. **Thử chạy thật trên 4 bộ trang phục của anh_sang_3d?** *Cập nhật 2026-12-19:* đã tải và dựng xong (app `xuong/ngoai/see_through/MO_see_through.cmd`), đã chạy 1 ảnh. Nhưng 4 bộ đó là ảnh **không có đầu**, mô hình sẽ báo lỗi. Muốn thử thì cần ảnh có người mặc, hoặc ghép thêm đầu vào ảnh.
   - Đề xuất: có, nhưng làm khi GPU rảnh. Chạy ở độ phân giải 1024, bật `--group_offload`.
   - Kết quả đo được: tỷ lệ món đồ được nhận đúng nhóm, và độ sạch của đường viền so với cách tách nền bằng ngưỡng hiện nay.
2. **Mượn các mẹo 1–4 ở §13.1 vào anh_sang_3d,** viết lại chứ không chép? Đề xuất: làm mục 1 trước, vì rẻ và chắc chắn có lợi.
3. **Đối chiếu bộ 23 nhãn với cách phân loại của `quan_ao`?** Việc này nhỏ, chỉ là tài liệu.

## 15. Cái gì đã kiểm, cái gì là suy đoán, cái gì chưa kiểm

- **Tự kiểm trong mã:**
  - danh sách nhãn V3;
  - hai danh sách lớp thân / đầu;
  - tham số mặc định;
  - cách gán độ sâu và sắp lớp;
  - luật quanh mặt;
  - các lỗi `io_utils.py:542`, `:549`, `torchcv.py:19`, `:46`, `:72-75`, `parse_live2d.py:462`;
  - nhiễu chung;
  - `break` trong VAE;
  - cách đổi hình và chèn khối của chú ý chéo, khởi tạo bằng 0;
  - mô hình gốc Animagine;
  - luật tóc trước/sau;
  - thứ hạng chồng lớp;
  - `package.py` không ai gọi;
  - phông chỉ dùng để gỡ lỗi.
- **Subagent đọc, tôi chưa mở lại từng dòng:**
  - các lỗi huấn luyện ở §6;
  - chi tiết quét an toàn ở §11;
  - số đếm thẻ;
  - cấu trúc VAE và Marigold3D.
- **Từ bài báo:** bài được đọc ở bản HTML qua công cụ tóm tắt; **số liệu chưa đối chiếu với PDF**.
  - Bảng 1 (SAM+LaMa / bỏ module nhất quán / đầy đủ): LPIPS 0,288 / 0,195 / 0,155; PSNR 12,28 / 16,24 / 18,30; SSIM 0,8445 / 0,9053 / 0,9230; FID 81,14 / 16,71 / 18,37.
  - Độ sâu: AbsRel 0,1549 → 0,0943; δ1 0,8427 → 0,9103.
  - Hạn chế tác giả tự nêu (§6, Phụ lục F):
    - lớp hơi tràn ra ngoài cơ thể;
    - ranh giới độ sâu không ổn định;
    - áo trên/áo dưới và giày đôi khi bị nhầm;
    - nét gạch bóng mảnh bị mờ.
  - Phụ lục D có phản hồi của hoạ sĩ. Bài không có mục riêng về đạo đức.
- **Suy đoán:**
  - toàn bộ lợi ích với dự án ta;
  - (thời gian chạy trên máy ta: nay đã đo, xem §8);
  - giấy phép của BallonsTranslator;
  - nguyên nhân NaN ở issue #25/#53.
- **Chưa kiểm:**
  - mới chạy MỘT ảnh dựng 3D (§8); chưa chạy trên 4 bộ trang phục của anh_sang_3d. Các bộ này là ảnh không đầu, nên phải ghép thêm đầu hoặc dùng ảnh có người mặc;
  - chưa mở ảnh mẫu;
  - chưa đọc kỹ giấy phép Hunyuan3D để biết hai bên có xung đột không;
  - chưa đo dung lượng hai bản NF4.
