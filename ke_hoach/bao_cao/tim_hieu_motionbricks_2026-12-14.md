# Tìm hiểu NVIDIA MotionBricks (2026-12-14)

Chỉ đọc web, không tải gì, không cài gì. Nguồn ghi sau mỗi ý. "Chưa xác minh" = chỉ thấy ở báo chí/bản sao, không thấy ở nguồn chính thức.

Nguồn chính: [GitHub NVlabs/motionbricks](https://github.com/NVlabs/motionbricks) (README), [LICENSE](https://github.com/NVlabs/motionbricks/blob/main/LICENSE), [Hugging Face nvidia/motionbricks](https://huggingface.co/nvidia/motionbricks), [arXiv 2604.24833](https://arxiv.org/abs/2604.24833), [NVIDIA Open Model License](https://www.nvidia.com/en-us/agreements/enterprise-software/nvidia-open-model-license/), [SOMA-X model card](https://nvlabs.github.io/SOMA-X/stable/model_card.html).

## 1. Nó là gì

- Mô hình sinh chuyển động thời gian thực cho nhân vật người và robot (SIGGRAPH 2026). Cho 4 tư thế gần nhất (ngữ cảnh) + 1 đến 4 tư thế đích, nó "điền" chuyển động ở giữa. Gồm 3 mô-đun: dự đoán thời lượng + đường đi của gốc (root), transformer token có che, và bộ giải mã VQ-VAE. (README)
- Mỗi lần sinh ra 0,6 đến 1,9 giây; muốn dài hơn thì nối nhiều lần, dùng 4 khung cuối làm ngữ cảnh kế tiếp. Đầu ra 30 khung/giây. (README)
- Bộ xương: **SOMA** (người, 77 khớp không tính gốc giả; theo SOMA-X) và **Unitree G1** (robot). README không nhắc SMPL. Hai bộ trọng số không dùng lẫn được. (README, HF, SOMA-X model card)
- Root motion: có, do mô-đun root dự đoán. README không nêu chi tiết từng khớp; cần đọc tài liệu API trong repo.
- Điều khiển: **KHÔNG có chữ (text prompt)**. Điều khiển bằng tư thế đích/khung khoá, lệnh vận tốc, chọn kiểu (style). "Smart Primitives" biến tư thế đích thành hành vi đi lại/tương tác với vật. Có đi bộ, chạy, đi ngang, ngồi xổm, 6 kiểu. (README, arXiv)
- arXiv nói huấn luyện trên "hơn 350.000 clip"; tìm kiếm cho thấy bộ BONES-SEED chính thức có 142.220 clip (350K có thể là số cặp) — chưa xác minh, không quan trọng với ta.

## 2. Giấy phép (điểm quan trọng nhất)

| Thành phần | Giấy phép | Nguồn |
|---|---|---|
| Mã nguồn | Apache 2.0 | LICENSE, README |
| Trọng số (SOMA, G1) + ONNX | **NVIDIA Open Model Agreement/License** — NVIDIA ghi "commercially usable", cho dùng, sửa, phân phối, bán; NVIDIA không đòi quyền sở hữu đầu ra | HF, README, trang giấy phép |
| Clip mẫu (BVH/CSV, "BONES") | NVIDIA Sample Data Evaluation License — chỉ để thử/đánh giá nội bộ, KHÔNG dùng thương mại | LICENSE, HF |
| Tài liệu/ảnh | CC-BY-4.0 | LICENSE |

Điều kiện của giấy phép mô hình (trang NVIDIA): phải kèm bản giấy phép + dòng ghi nhận "Licensed by NVIDIA Corporation under the NVIDIA Open Model License" trong file Notice; không được tắt/lách "guardrail" (mất quyền tự động); mất quyền nếu kiện NVIDIA về bản quyền/bằng sáng chế của mô hình; NVIDIA có thể cập nhật điều khoản; người dùng bồi thường NVIDIA cho khiếu nại bên thứ ba; luật Delaware.

Điểm còn mờ (cần người có thẩm quyền đọc):
- File LICENSE của repo nói giấy phép clip mẫu "không áp cho trọng số/ONNX/scene" nhưng KHÔNG nêu rõ trọng số theo giấy phép nào; chỉ trang HF và README mới nêu Open Model Agreement. Hai nguồn hơi lệch nhau về chỗ ghi.
- Thẻ HF nói **không mô tả dữ liệu huấn luyện** và repo không kèm dữ liệu/quy trình huấn luyện. Dữ liệu huấn luyện (BONES-SEED của Bones Studio, một phần "tư hữu") có điều khoản riêng; ta không biết nó có ràng buộc gì lên đầu ra. Chưa xác minh.
- BONES-SEED (nếu muốn tự lấy) cần đăng ký đồng ý giấy phép trên HF, ~45 GB mỗi bộ — không cần cho việc dùng trọng số có sẵn.
- Đây không phải tư vấn pháp lý.

So với tiền lệ của dự án: MotionBERT trọng số huấn luyện trên Human3.6M (phi thương mại) đã được ghi "lưu ý giấy phép" trong `dong.md`. MotionBricks tốt hơn rõ rệt: giấy phép nêu thẳng "thương mại được".

## 3. Yêu cầu chạy

- Runtime chính thức dùng **TensorRT** nên **cần GPU NVIDIA**; thử trên Windows và Linux x86-64 với RTX 4090. Cần Python (có file `.python-version`, README không nêu số), Warp, Newton, Git LFS, `uv`. Lần chạy đầu mỗi mô hình dựng "plan" TensorRT vài phút. (README)
- README không nêu dung lượng trọng số; không tìm thấy ở nguồn chính thức. ONNX đã đóng sẵn trong `motionbricks/assets/onnx`. Checkpoint lấy bằng `hf download nvidia/MotionBricks` (có thể chỉ `soma/*`).
- CPU: README không nói. Vì có ONNX nên về nguyên tắc chạy được bằng onnxruntime CPU, nhưng **chưa ai xác nhận** trong nguồn đọc được.
- **Máy này (đo bằng lệnh chỉ đọc):** GPU NVIDIA GeForce RTX 4060 Ti, 16 GB (đang dùng 15,6 GB bởi tiến trình khác, `strata.exe` + trình duyệt...; VRAM trống rất ít), driver 616.92, CUDA 13.4, Windows 10. `python --version` = 3.13.17. Chưa kiểm tra TensorRT/uv/git-lfs có sẵn không.
  - Lưu ý: Python 3.13 có thể không khớp với phiên bản repo yêu cầu; `uv` sẽ tự lấy bản đúng.

## 4. Xuất ONNX / chạy ngoài Python

- Repo có sẵn ONNX và trình xuất `tools/onnx` (`motionbricks-onnx --model soma|unitree_g1`, FP32 mặc định, FP16 tuỳ chọn). Tức **suy luận từ Rust qua `ort` về lý thuyết khả thi**: 3 mô hình ONNX + phần "keo" (token hoá, nối khung, chuẩn hoá, tính tư thế từ đầu ra, logic Smart Primitives) đang viết bằng Python — phần keo này mới là công việc thật, phải port sang Rust hoặc giữ Python.
- Cách an toàn và rẻ nhất: **dùng làm công cụ sinh clip ngoại tuyến** (Python + GPU sinh → xuất BVH/npz → Rust nhập qua bộ nhập BVH đã có). Chưa rõ repo có sẵn bước xuất BVH cho clip sinh ra không (có "Inbetweener" và editor; chưa kiểm).
- Một bản chuyển GGML của bên thứ ba cho G1 tồn tại trên HF (LocalAI-io) — bên thứ ba, chưa xác minh, không liên quan SOMA.

## 5. Liên hệ dự án

Đã đọc `ke_hoach/bao_cao/dong.md` và danh sách `crates/xuong-dong-tac/src`:
- Miền DONG sinh động tác **bằng thủ tục** (không học máy): `di_bo`, `chay`, `ngoi`, `quay_nguoi`, `dung_nghi`, `tho`, `thu_bien_do` (7 bộ sinh, trait `BoSinhDongTac`). Khớp theo luật chung, chấm bằng thước số (trượt chân, trọng tâm trong đế, gai, giới hạn khớp...), chạy trên "khung thật A" = nhân vật nữ người lớn dựng sống (antonia/makima, 55 xương theo bảng giới hạn khớp, 17 xương VRM bắt buộc).
- Đã có đường nhập chuyển động ngoài: BVH/FBX → bộ nhập Rust (`xuong-dong-nhap`); FBX Kenney CC0 thử xong (32/58 xương ánh xạ); video → BVH (YOLO + MotionBERT, mới là công cụ ngoài, không đóng gói vì AGPL và MotionBERT phi thương mại).
- Vì vậy MotionBricks chỉ là **một nguồn BVH nữa**, đi vào đường nhập sẵn có. Không cần đụng miền sinh thủ tục.

Cách ghép (nếu thử):
1. Chạy MotionBricks SOMA ngoại tuyến sinh clip đi/chạy/rẽ/dừng → xuất BVH 30 fps (xương SOMA 77 khớp, có ngón tay, ngón chân).
2. Ánh xạ SOMA → 55 xương/VRM của ta: gần như 1-1 với thân, tay, chân; ngón dùng khớp 25 hàng ngón; bỏ khớp thừa (mặt/tròng mắt nếu có). Làm bằng bảng tên xương trong bộ nhập BVH sẵn có.
3. Retarget: tỉ lệ SOMA ≠ khung A → cần chuẩn hoá chiều dài chân/sải, dùng lại `xuong-dong-ik`/`xuong-dong-tron` và thước trượt chân đã có; đo bằng cổng DONG-8.2 (T-trượt, chìm, vượt giới hạn khớp).
4. Cẩn thận tỉ lệ 77 khớp "SOMA Uniform" so với bản BVH sinh ra; cần xem bộ xương mặc định của clip (tài liệu `docs` trong repo).

Độ khó: ngoại tuyến (Python → BVH → bộ nhập có sẵn): **thấp–vừa** (vài ngày, chủ yếu cài đặt môi trường và bảng ánh xạ). Chạy suy luận trong Rust (ort): **cao** (phải port phần keo + Smart Primitives; chưa rõ tài liệu). Điểm phải kiểm: chất lượng đi bộ trên khung nữ người lớn, và có sinh được bước chân "đế thật" hay không (ta chấm trượt chân rất chặt).

## 6. Kết luận

**Dùng được có điều kiện**, theo hướng **công cụ sinh dữ liệu ngoại tuyến**, KHÔNG nhúng suy luận vào app Rust ngay.
- Giấy phép: mã Apache 2.0 và trọng số Open Model Agreement (thương mại được theo NVIDIA, có điều kiện Notice/guardrail) là tốt nhất trong các nguồn từng xét; nhưng clip mẫu BONES chỉ để đánh giá, và nguồn gốc dữ liệu huấn luyện chưa rõ.
- GPU: cần NVIDIA (TensorRT). Máy này có RTX 4060 Ti 16 GB nên phù hợp, nhưng VRAM đang gần đầy do tiến trình khác — phải đóng bớt trước khi chạy.
- Không điều khiển bằng chữ; phải đưa tư thế đích/vận tốc.

Bước tiếp theo nếu muốn thử (cần người dùng đồng ý trước):
1. Đồng ý điều khoản NVIDIA Open Model License (và tự đọc dòng guardrail, Notice, bồi thường).
2. Cho phép tải: repo `NVlabs/motionbricks` (có Git LFS, kèm ONNX; kích thước chưa biết, ước vài trăm MB tới vài GB — chưa xác minh) và có thể `hf download nvidia/MotionBricks --include "soma/*"` (chưa rõ dung lượng; không cần nếu chỉ chạy ONNX có sẵn); cài `uv`, TensorRT, Warp, Newton (môi trường vài GB). Dự kiến môi trường riêng ngoài cây crate như `_moi_truong_yolo` (~4,5 GB).
3. Không cần tài khoản đăng nhập theo README (thẻ HF không nói rõ có "gated" không — nếu HF bắt đăng nhập/đồng ý điều khoản thì cần người dùng tự làm).
4. Thử một clip đi bộ → BVH → bộ nhập Rust → cổng DONG-8.2; đánh giá trượt chân và giới hạn khớp.
5. Đừng bỏ clip mẫu BONES vào bản phát hành; nếu phát hành trọng số/ONNX thì kèm Notice.
