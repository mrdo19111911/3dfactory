# Luật làm việc cho mọi subchat miền của app `xuong`

Phiên điều phối mở mỗi miền một subchat. File này là luật chung; đọc cùng `00_quy_uoc.md`.

## Bối cảnh
- Dự án `D:\single-person-v4`: KHÔNG có git, rất nặng (>30 GB) — không quét toàn cây, không đọc file nhị phân.
- Mục tiêu: một app Rust duy nhất trong `D:\single-person-v4\xuong` — thanh trượt → thân người → xương VRM +
  xương phụ → da → mặt → tóc/quần áo → chuyển động → cửa sổ xem → xuất GLB/VRM, mức phim.
- Phần tính toán cũ là Python (`D:\single-person-v4\bo_xuong`; nguồn `D:\single-person-v4\newcharmorph` CHỈ ĐỌC).
  Bản Python giữ làm ĐÁP ÁN (golden) để so; bảng chốt: `xuong/vang/CHOT_PYTHON.md`.
- Thiết kế + checklist: `xuong/ke_hoach/01…07_*.md` (theo miền), `KIEN_TRUC.md`, `CHECKLIST.md`, `CAU_HOI.md`
  (ba file gộp; khi đã có thì THẮNG file miền nếu lệch). Handoff:
  `C:\Users\Ryzen\.claude\handoffs\d-single-person-v4-xuong.md`.

## Quyết định kiến trúc đã chốt (thắng mọi file miền)
- Kiểu dùng chung: crate `xuong-kieu` (miền LÕI). `xuong-loi` là lõi plugin cũ, KHÔNG phải nó.
- Đọc .npz/.npy: `xuong-npz` (miền LÕI, đã có). So với đáp án: `xuong-vang` (miền LÕI). Hạ tầng sinh đáp án
  Python: `xuong/vang_py/chung.py` (đã có); đáp án nằm trong `xuong/vang/<mien>/`.
- Gắn da: `xuong-da` (miền DA). Miền XEM dùng nó, không tạo `xuong-gan-da`.
- Đọc/ghi GLB: `xuong-glb` (miền XUẤT). Miền XEM dùng nó, không tạo `xuong-doc-glb`. `xuong-xem/src/doc`
  hiện có giữ nguyên cho tới khi `xuong-glb` đọc được tương đương.
- Hệ trục Rust: glTF (mét, y lên, mặt +z), f32 ở interface chung; tính toán bên trong được dùng f64.
- Crate ứng dụng (miền XEM/GD) là nơi DUY NHẤT ghép các miền.

## Sở hữu file
- Mỗi subchat CHỈ sửa trong các thư mục crate của miền mình (`xuong/crates/<crate của miền>/`), thư mục đáp án
  `xuong/vang/<mien>/`, script sinh đáp án `xuong/vang_py/sinh_<mien>*.py`, và `xuong/ke_hoach/bao_cao/<mien>*.md`.
- KHÔNG sửa: `xuong/Cargo.toml` gốc (miền LÕI giữ; thành viên workspace khai bằng `crates/*` nên crate mới tự
  vào), crate của miền khác, `CHECKLIST.md`, `KIEN_TRUC.md`, `bo_xuong/` (chỉ đọc; là đáp án), `newcharmorph/`.
- Cần kiểu/hàm mới trong `xuong-kieu` hoặc crate miền khác: KHÔNG tự định nghĩa lại ở interface công khai.
  Ghi yêu cầu vào `xuong/ke_hoach/yeu_cau/<mien_xin>_gui_<mien_nhan>.md` và báo phiên điều phối; trong lúc chờ,
  dùng kiểu tạm RIÊNG TƯ trong crate mình để không bị chặn.
- `Cargo.toml` của crate mình phải LUÔN hợp lệ (manifest hỏng làm hỏng build của mọi subchat). Phụ thuộc ngoài
  chỉ dùng crate đã có trong `xuong/Cargo.lock`; crate khác phải hỏi người dùng qua phiên điều phối.

## Cách làm
- Phiên subchat KHÔNG tự viết code: chỉ launch và quản lý subagent (Agent tool, luôn `model: "opus"`), chia tối
  đa việc song song (mục tiêu 3–6 subagent cùng lúc mỗi subchat), mỗi subagent một tập file riêng.
- Mỗi mục checklist: agent tác giả → agent KIỂM ĐỘC LẬP (khác tác giả, tự đo lại) → mới báo "đạt".
- Interface + dữ liệu giả trước; module chạy độc lập. File < 200 dòng (trần 300), hàm < 100 dòng;
  `lib.rs`/`main.rs` chỉ khai báo. Tên tiếng Việt không dấu, chú thích tiếng Việt có dấu.
- Cargo dùng chung một thư mục build: tối đa 2 subagent chạy cargo cùng lúc mỗi subchat; chỉ
  `cargo check -p <crate mình>` / `cargo test -p <crate mình>`, không build cả workspace, không tạo target riêng.
- Env Python: `OPENBLAS_NUM_THREADS=1 PYTHONIOENCODING=utf-8 PYTHONPATH=D:/single-person-v4
  SP4_GOC='D:\single-person-v4'`; pytest thêm `-p no:cacheprovider`. Lệnh > 2 phút chạy nền.

## Cấm
- Xoá bất kỳ file nào, hoặc lệnh không hoàn tác được, khi chưa hỏi người dùng.
- Tải gì từ mạng ngoài crate đã được phép.
- Xử lý model học sinh/vị thành niên hay danh sách loại trong `nguoi3d/vi_du/_thong_ke_ds.py`; chỉ dùng nguồn
  mặc định của `bo_xuong.ghep.nap_nguon`. Không dùng MB-Lab, không lấy file của Epic. Sửa code theo luật
  chung, không sửa dữ liệu model.
- Đụng `D:\single-person-v4\.claude\`, `_cho_xoa/`; ghi vào `models/`, `nguoi3d/`, `newcharmorph/`.
- Tắt tiến trình không do mình mở (người dùng đang mở một cửa sổ `xuong-xem.exe`).

## Báo về
- Luôn trả lời tiếng Việt, đơn giản. 400 ký tự đầu của tin phải đủ ý: mục (ID) nào đạt, lệnh kiểm + kết quả
  nguyên văn, điều chưa đạt, câu hỏi cần người dùng quyết.
- Báo cáo chi tiết: `xuong/ke_hoach/bao_cao/<mien>.md` (viết lại toàn bộ mỗi lần), có bảng
  `ID | trạng thái | lệnh kiểm | kết quả | file báo cáo kiểm độc lập`. Phiên điều phối dựa vào bảng này để
  cập nhật `CHECKLIST.md`.
- Kết thúc lượt khi xong một ĐỢT của file miền (đừng chạy một mạch tới hết); phiên điều phối sẽ nhắn tiếp.
