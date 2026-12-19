//! Kết quả của một lệnh con (văn bản + JSON) và cách in ra màn hình.

use std::io::Write;
use std::path::Path;

use serde_json::Value;

/// Mỗi lệnh con trả về cả hai dạng; `--json` chọn dạng nào được in.
#[derive(Debug, Clone)]
pub struct Ra {
    pub van_ban: String,
    pub json: Value,
}

/// Đường dẫn thành chuỗi để in / đưa vào JSON.
pub fn duong(p: &Path) -> String {
    p.display().to_string()
}

/// In kết quả ra stdout: văn bản, hoặc JSON trên một dòng. Ống bị đóng sớm thì bỏ qua, không hoảng.
pub fn in_ket_qua(ra: &Ra, json: bool) {
    let chu = if json { ra.json.to_string() } else { ra.van_ban.trim_end().to_string() };
    let _ = writeln!(std::io::stdout(), "{chu}");
}

pub fn phien_ban() -> Ra {
    let so = env!("CARGO_PKG_VERSION");
    Ra { van_ban: format!("xuong {so}"), json: serde_json::json!({ "phien_ban": so }) }
}

pub fn tro_giup() -> Ra {
    Ra { van_ban: TRO_GIUP.to_string(), json: serde_json::json!({ "tro_giup": TRO_GIUP }) }
}

pub const TRO_GIUP: &str = "\
xuong — xưởng 3D: gom nhiều máy dòng lệnh thành một, theo hướng plugin

CÁCH DÙNG
  xuong plugin
      Liệt kê plugin: tên, mô tả, các lệnh.
  xuong lenh <plugin>[.<lenh>]
      Chi tiết lệnh: cổng vào/ra (loại file, tuỳ chọn hay không), tham số và giá trị mặc định.
  xuong chay <plugin.lenh> [--vao cong=tep]... [--ra cong=tep]... [--ts ten=gia_tri]...
                           [--ts-tep ten=tep]... [--xem cong]
      Chạy một lệnh. Cổng ra không truyền --ra thì ghi vào ./xuong_ra/<plugin>_<lenh>_<cong>.<loai>.
      --ts-tep đọc giá trị tham số từ file (cho mã dài). --xem đưa file của cổng ra đó lên trang xem.
  xuong luong <tep.toml> [--ra <thu_muc>] [--bien ten=gia_tri]... [--khong-nho] [--kiem] [--xem]
                         [--cua-so]
      Chạy một luồng nhiều bước. Kết quả mặc định ở <thư mục file luồng>/ra/<tên luồng>.
      --kiem chỉ kiểm và in thứ tự chạy. --khong-nho chạy lại mọi bước. --xem đưa mục xem cuối lên trang xem.
      --cua-so mở mục xem cuối trong cửa sổ riêng (xuong-xem, đặt cạnh xuong); xuong không chờ cửa sổ đóng.
  xuong xem <tep.glb> [--ghi-chu \"...\"] [--kenh hien_tai] [--ten \"...\"]
      Đưa một file GLB lên trang xem sống (viewer/xem_song.html).
  xuong xuat [--dang glb|vrm|web] <vao> <ra> [--nguon <tep.npz>] [--clip <ten>] [--k 4|8] [--gia]
      Xuất người ra tệp MỚI (không bao giờ ghi đè). <vao> là `gia` (người giả, tầng giả), tệp nguồn .npz,
      hoặc tệp dự án .xuong.json (cần --nguon hoặc --gia). Không có --dang thì theo đuôi của <ra>.
  xuong kiem <lenh> ...
      Chạy bộ kiểm của xưởng (xuong-kiem): vd `xuong kiem cong --muc LOI-1.1`. Mã thoát theo xuong-kiem
      (0 đạt, 1 trượt, 2 sai tham số). Thư mục gốc xuong/ tự tìm từ thư mục hiện tại; đặt --goc để chỉ rõ.
  xuong tro-giup | --help | -h        In trợ giúp này.
  xuong --version                     In phiên bản.

TUỲ CHỌN CHUNG (đặt trước hoặc sau lệnh con)
  --plugins <thư mục>   Nơi chứa các plugin. Mặc định: biến môi trường XUONG_PLUGINS; không có thì tìm thư mục
                        `plugins` đi ngược từ chỗ đặt file chạy; không thấy nữa thì ./plugins.
  --viewer <thư mục>    Thư mục trang xem. Mặc định: XUONG_VIEWER; không có thì tìm `viewer/xem_song.html`
                        đi ngược từ thư mục plugins.
  --json                In kết quả dạng JSON trên một dòng.

MÃ THOÁT
  0 xong;  1 lỗi khi chạy (chương trình ngoài lỗi, lỗi đĩa);  2 dùng sai, mô tả sai, hoặc không thấy.

Plugin `gia` luôn có sẵn để thử: xuong chay gia.tao --ts noi_dung=xin_chao
Plugin `khung_rs` (Rust, GD-9.2) cũng luôn có: xuong lenh khung_rs.nguoi
";
