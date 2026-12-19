# Đọc trước: chuỗi video → BVH là CÔNG CỤ NGOÀI

Các script video trong thư mục này chạy bằng Python của `_moi_truong_yolo\` (torch CUDA + ultralytics). Chúng **không**
thuộc app `xuong`: không crate Rust nào phụ thuộc chúng (đã kiểm 2026-12-12: không `Cargo.toml` nào nhắc
ultralytics/yolo/torch/pyo3; test Rust không gọi Python). App chỉ đọc **file BVH** do công cụ này sinh ra.

## Giấy phép từng phần
| Phần | Giấy phép | Hệ quả |
|---|---|---|
| ultralytics 8.4 (mã YOLO) | AGPL-3.0 | KHÔNG đóng gói / liên kết vào app. Chỉ chạy cục bộ như công cụ riêng |
| Trọng số `yolo11m-pose.pt` (Ultralytics) | AGPL-3.0 (hoặc giấy phép Enterprise của Ultralytics) | Như trên |
| MotionBERT (mã, `mb_mo_hinh.py` viết lại rút gọn) | Apache-2.0 (`_trong_so/LICENSE_MotionBERT.txt`) | Dùng được, giữ thông báo |
| Trọng số MotionBERT-Lite h36m_global | Apache-2.0 theo kho tác giả; NHƯNG huấn luyện trên Human3.6M (giấy phép dữ liệu chỉ cho nghiên cứu, phi thương mại) | Cần xem lại trước khi dùng thương mại |
| torch / torchvision | BSD-3-Clause | — |
| opencv-python, numpy | Apache-2.0 / BSD-3-Clause | — |
| BVH đầu ra | dữ liệu của người dùng; theo giấy phép của VIDEO nguồn | Ghi nguồn video (xem `ngoai/video_thu/NGUON.md`) |

## Cách chạy (PowerShell hoặc bash, trong thư mục này)
```
_moi_truong_yolo\Scripts\python.exe video_sang_bvh.py <video> <ra.bvh> [--cao 1.70] [--cat-hz 6] [--fps N] [--de]
_moi_truong_yolo\Scripts\python.exe do_sai_so_video.py <ra.bvh> [--cao 1.70] [--toc-do <video_dai>] [--dap-an <npz>]
_moi_truong_yolo\Scripts\python.exe ve_video_3d.py <video> <ra.bvh> <anh.png>
_moi_truong_yolo\Scripts\python.exe ca_chuan_tong_hop.py <dap_an.bvh> <ra.mp4>   # ca chuẩn tổng hợp
```
Video `.ogv` (Theora) OpenCV không đọc được → đổi sang mp4 trước bằng `ngoai/ffmpeg`. Kiểm trong app:
`cargo test -p xuong-dong-nhap --offline --test video_bvh` (đọc `ngoai/video_thu/ra/*.bvh`).

## Giới hạn
- Một người (người to nhất ở khung đầu, rồi bám theo IoU). Không có người ở > 30 % khung → in CẢNH BÁO.
- Độ sâu do MotionBERT đoán: tay hay bị dang sang ngang khi quay nghiêng; tay/chân phía xa bị che thì lệch dài (đối xứng cẳng tay lệch 18–48 %).
- Tỉ lệ tuyệt đối theo `--cao` (giả định). Quỹ đạo gốc gồm cả chuyển động camera (camera lia → người "trượt").
- Khung xương 19 xương VRM, không ngón tay, bàn chân chỉ theo hướng hông. Video < ~14 fps (với `--cat-hz 6`) thì bộ lọc mượt tự tắt.
- Không có đáp án 3D thật cho video thật: không đo được sai số 3D tuyệt đối (xem `kiem/anh_moi/cho_duyet/dong_video_ghi_chu.md`).
